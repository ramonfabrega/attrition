# `tools/trace/` — the draw-site trace and function coverage of the original

`rontrace.dll` runs inside `riseofnations.exe` under Wine. Choose the
record that answers your question.

- **Which function drew?** A draw records the RNG, seed before the step,
  sim-frame, return address and two more frames of the `ebp` chain. This
  identifies the site even when the dump shows no outcome (`docs/SYNC.md` §6).
- **Which functions ran?** Coverage starts from the 48,233 entries in
  the Ghidra export. Check exclusions before interpreting a missing hit.
  Use a window for per-frame coverage.
- **What did a function return?** Call proxies pair arguments and results.
  For example, `PathFinder::calc_cost` gives the per-step price missing
  from `PATHFINDER` dumps (`docs/PATHFINDER.md` §10).

For the evidence see `docs/ORACLE.md`, “The draw-site trace and function coverage”.

## Pieces

| Task | Start here |
| --- | --- |
| Build and check the DLL | [Running a trace](#running-a-trace) · `build.sh`, `tracer.c`, `stamp.py` |
| Choose functions to trace | [The call proxies](#the-call-proxies) · `CALLS` in `tracer.c` |
| Stage input or request a dump | [Frame commands](#frame-commands) · `rontrace.cmd` |
| Check orders and modifiers | [Order commands](#order-commands) · `issue_guard.h`, `queue.h` |
| Inspect a log or cut a window | [Reading it](#reading-it) · `report.py`, `cut.py` |
| Compare state | [Checksums and ranges](#checksums-and-ranges) · `checksums.h`, `ranges.h`, `ranges.py` |
| Inspect rendering or time a dump | [Optional probes](#optional-probes) · `card.h`, `dumptime.h`, `dumptime.py` |
| Read split archives | [Large files](#large-files) · `split.py` |

Keep `rontrace.dll`, `rontrace.funcs`, `rontrace.cfg`,
`riseofnations_trace.exe` and `rontrace.log` out of git. A trace contains
executable addresses. The capture pool stages files in a fresh directory.
A manual build writes into the supplied install (`/game` is gitignored).

## Running a trace

Use the click-free pool described in [the oracle runbook](../../docs/ORACLE.md),
“The click-free lanes are a pool”. It needs RonDriver's GUI session.
The pool selects the install and profile and holds the lane lock through
`tools/gamelog/winelaunch.sh`. WineHQ replaced CrossOver. The mouse queue
retired in item 3485.

1. Choose a fresh absolute output path. Pass the scenario and options to
   `zsh tools/gamelog/viadriver.sh tools/explore/golden_capture.sh <out> …`.
2. Wait with `zsh tools/gamelog/waitrun.sh <viadriver-log>` using the log
   path it prints. Check the receipt for the selected map and trace.
3. [Read the trace](#reading-it) from that map's directory. The logger
   flushes at frame boundaries, so interruption can lose the current frame.

### Coverage settings

For the first four frames pass `--cover "cover=1 window=0-3"`. The
runner writes each key on its own line in `rontrace.cfg`.

- `cover=0` skips coverage stubs. Use it to follow the draw stream.
- `cover=1` records each function's first entry. Every covered call pays
  for a stub, with a two-instruction fast path after the first hit outside
  a window. Coverage works under Wine again since 2026-09-08
  (`docs/ORACLE.md`, “Coverage is back”).
- `window=LO-HI` re-arms coverage at the start of each sim-frame in the
  inclusive range. Outside it the cumulative record remains available.
  `report.py frames` explains which sources can place later calls.
- `callwin=LO-HI` selects the sim-frames to log at proxied sites. Use
  `--callwin LO HI` to set the window explicitly. Without the config key
  the DLL leaves those sites alone, as in captures through run54.

### Build files

`build.sh <install>` compiles `tracer.c` with Homebrew LLVM's clang,
`llvm-dlltool` and the pinned toolchain's `rust-lld -flavor link`.
`kernel32.def` lists the stdcall imports for `llvm-dlltool -k`.
The freestanding 32-bit DLL uses kernel32 only, with no CRT or floats.

- `stamp.py` records the DLL and source hashes after linking. Rebuild
  after editing `tracer.c`, especially before running commands with `@`.
- `funcs.py` reads `INDEX.tsv` and the executable with Capstone via `uv run`.
  Each 52-byte coverage entry holds the displaced prologue and rel32
  branch fixups. `rontrace.funcs.excluded.txt` explains each omission.
- `patch_exe.py` adds a section with a copy of the import table and a
  descriptor for `rontrace.dll` to `riseofnations_trace.exe`. The original
  `riseofnations.exe` stays intact.

The DLL traces both `Random::get` overloads, `MathUtilFuncSet::rand_real`,
`Random::reseed` and `Game::do_frame`. At attach, coverage places a `jmp`
at each included entry. Its stub records the hit and runs the displaced
instructions without `int 3` exceptions or restores. The separate `wow64bop.c`,
`.def` and `.sh` reproduce the Wine fault described in `docs/ORACLE.md`,
“Coverage is back”. On Apple Silicon, a code write or `popad`/`popfd`
during another thread's syscall broke its 32→64 switch. The stubs avoid both operations after attach.
The C header comment lists each case and verdict.

## The call proxies

`tracer.c`'s `CALLS` table names functions whose *answer* is the question.
Each is replaced by a proxy that logs the arguments, calls the original
through the displaced-prologue trampoline, and logs `eax` — so the record is
`(arguments, return)` rather than "this ran". The arguments live in the
proxy's own frame, so recursion and re-entrancy cost nothing.

Eight are proxied today. Two are `docs/PATHFINDER.md`'s:
`PathFinder::astar_path@00683770`, whose entry and return **delimit one
search**, and `PathFinder::calc_cost@00684e50`, which is §5's per-step price.
Three are `docs/SYNC.md` §3.9's, and together they are **the record owner 9
never had**: `Unit::do_air_physics@005e86d0` brackets one flying unit's
frame and carries the patrol point it steers at, `Unit::air_turn_speed@
005ea390` answers the frame's turn rate (and so the bank angle nothing
dumps), and `Unit::set_new_location@005f8d20` is where the step landed.
`report.py … calls` prints them nested, with each world coordinate's cell
beside it; `rondata::trace::Call` is the Rust reader, so a `#[test]` can put
the original's price beside the simulation's for the same step.

Three more are `docs/ROADS.md` §7.2's, and they are the same trick with a
predicate where the mutator was: `PathFinder::astar_caravan_road@00685990`
brackets one road plan, `PathFinderData::valid_roadcoord@00688740` is the
gate — **the only record that carries a candidate's coordinate** — and
`PathFinder::calc_road_cost@00686300` is the price.
`rondata::trace::Trace::road_nodes` pairs each price with the gate that
returned just before it, because `calc_road_cost` is handed a pooled
`PathNode *` and its own arguments name no tile at all.

**The bracket is the identity.** `set_new_location` is taken by every unit
that moves, so what makes a record a *bird's* is that a `do_air_physics` on
the same `this` is still open when it returns — `Trace::air_frames` folds on
that, and `Trace::air_births` picks out the `(x, y, 1, 1)` call that put the
unit down before it ever flew.

Adding a site needs three things from the listing, and getting any of them
wrong corrupts the stack rather than failing loudly: the **prologue bytes**
(at least five, whole instructions, no rel-relative operand), the **argument
count**, and the fact that it is `__thiscall` and callee-clean — read the
`ret <imm>` at the end of the function and divide by four. The table carries
the prologue it expects and refuses on a mismatch, which catches a wrong
address but not a wrong arity.

A proxied entry carries no coverage stub, so a proxied function has **no
HIT record**; `report.py blind` counts a `CALL` record as its entry instead.

**Probe builds claim ids 8 and up**, and three of them claim the same
ones: `RON_TARGET_PROBE` (the target triple, item 386), `RON_TURN_PROBE`
(the turn experiment) and `RON_LEADER_PROBE` (the AI's own offers —
`Leader::create_units@006c40a0` as the bracket, `MakeList::make_me@006c9be0`
as the offer, `Leader::make_this@006c94f0` as the purchase; `docs/AI.md`
§52, run114; and `Leader::check_income@006cc800`, the affordability factor, with
`TypeData::can_pay_cost@00667570` and `TypeData::get_cost@00664090` under
it — a hot site, so a one-frame `callwin` — item 3332). `RON_COLLIDE_PROBE` (the collision sweep, `docs/COLLISION.md`
§9.1) and `RON_GUARD_PROBE` (a unit's own step bracketed — `do_guard`,
`do_move`, `move_step`, `resolve_unit_collision`, `detect_unit_collision`,
`detect_boat_collision`, each `this` named by an `INFO 15`; item 696,
run191) claim 8 and up too. `tracer.c` refuses a build that defines two of them, and
since the seventh pass the `PROXIED` INFO record carries the site's id
beside the RVA it patched, so `report.py` and `rondata::trace` name a
log's sites from the log itself (`site_table`, `Trace::site_va`) rather
than from whichever table the reader happens to carry. A log older than
that has `0` in the id slot and falls back to the id table.

`RON_SITE_PROBE` (item 1444, runs606–608) occupies its own call-site lane:
`Leader::compute_site_stats`, `BuildTypeData::blocked_site` and
`BuildTypeData::blocked_tcoord`. Use a narrow `callwin`, including frame 0
for initial site selection. The candidate return record carries four output
integers, not a return value: output x, value, distance and output y.
`report.py calls` decodes all four signed 32-bit words. The generic Rust
`TraceCall.out` byte is not a decoder for the fourth word. The other two
probes report the ordinary return verdict. Combining this definition with
another lane that claims these IDs fails at compile time.

## Staging a scenario from a file: `rontrace.cmd`

The third instrument (`docs/ORACLE.md`, "The cheat channel"). One entry per
line, `<sim-frame> <text>`; at the entry of `Game::do_frame` for that frame
the text goes to `ConsoleWin::parse_cmd` exactly as the chat box would send
it with `cheat ` stripped — or, with a leading `!`, as a console command
(the console-only half of the table: `quit`, `ai off`, `pause`, `ffwd`).
`#` starts a comment. Lines run in file order; a frame lower than the
previous line's is clamped to it. ASCII only. Run16's scenario, which is
also the validation run (run16b):

```
300 peace who=1
330 add hoplite who=0 206,78
332 add supply who=0 208,80
334 add scout who=0 204,76
900 war who=1
1000 tech who=1 allegiance on
1300 die 9,0
1500 tech who=1 oath on
1700 add hoplite who=1 42,146
1900 tech who=0 allegiance on
2100 move 6 190,60
2400 !quit
```

A line runs before the frame's phases, so its effect is in the dump block
labelled `frame + 1` (the label is one ahead of the sim-frame). Each
executed line is an `INFO cmd` record — frame, line index, chat/console,
`parse_cmd`'s return — and `INFO cmds` at attach is the count parsed.
`no_mouse` is passed, so there is no cursor tile: always give `add`/`move`
their `x,y`. The line does not travel the order stream; a recording of the
run does not contain it. Nothing here is faster than the dump: at
`UNITS=3` the sim runs ~3 frames a second, so budget the frames.

Cost: with `cover=1` every call of every function takes its stub — the
recorded, no-window fast path is a flag test, and inside a window frame the
C callback runs once per function per frame. The draw hooks are plain jumps
and cost nothing measurable.

### Frame commands

In a `.cmd` file, each `@` line runs at the start of its frame unless
delayed with `@after`. For `@hold`, `until-frame` is inclusive.

| Command | Effect | Trace record |
| --- | --- | --- |
| `@click`, `@rclick`, `@cursor` | Set the pinned cursor and optionally click | `INFO 21` pin, `INFO 20` per line |
| `@key <vk>`, `@char <c>` | Send key down and up, or a character | `INFO 22` |
| `@hold <vk> <until-frame>` | Keep the given key down | `INFO 31` per line, `INFO 32` first held answer each frame |
| `@after <ms> <line>` | Run another `@` command after a wall-clock delay. Omit its leading `@`. | `I_AFTER` 24 at queue and execution |
| `@dumpall` | Request a full logger block for this frame | `I_DUMPALL` 23 |
| `@aim <cx> <cy>` | Aim the next `!` command at a land cell on this frame | `I_AIM` 33 |
| `@logdetail <mode> <type> <level>` | Set one logging detail until changed | `I_LOGDETAIL` 34 includes the previous byte |

**Input.** `click.h` uses `SysMessageHandler`. A click line or
`cursor=X,Y` in `rontrace.cfg` enables the pin on the first frame. The
vftable copies pin the renderer's cached cursor and drop mouse events
from the window procedure. In item 3437, run1050 and run1051 matched
run1032 and run1033 draw for draw.

`key.h` calls `SysMessageHandler::OnKey` (+0xc) or `OnChar` (+0x10)
directly through the shipped vftable. No cursor pin or modifier is sent.
Before the press, `KeyMap::lookup` reads the action for the current mode,
as in `on_key_down`. Bind a key in the staged profile with
`unattended_capture.py --bindkey ACTION=VK`. In run1057 all
three formation keys reached `process_form` (item 3442).

The first `@hold` activates `hold.h`. It checks the USER32 `GetKeyState`
import by name (IAT VA 0xac53e8) and returns 0x8000 during the span,
delegating otherwise. Without `@hold` the slot stays untouched.
`OnKey`, `Options::exec`, `do_formation`, `do_rotate` and
`Console::execute_at_cursor` all read modifiers here (item 3502, parked 3442a).

**Modal windows.** In solo play a menu or popup suspends `do_frame`.
Only files with `@after` enable `K_LOOP` at `Game::loop@00591570`.
The first `Game::loop` entry after `<ms>` runs `<line>`. In run1065 this
reached Game Menu → Options → checkbox → OK → Return to Game (item 3445).

**Dumps and console commands.** `@dumpall` sets `game_log.do_dump_all`
(+0x54, VA 0xeb13b4) until the next frame starts. `begin_frame` and
`end_frame` pass it to `full_dump`. The `dump_all` records include
`HOTKEYGROUPS` and leader options unavailable through `[End Frame]`
levels. In run1065 two requests
covered `groupdata_frames` 700, 701, 712 and 713. The same window grew
from 102.9 MB in run1063 to 224.9 MB, about 30 MB per full dump. The
draws matched run864 under rngcmp (item 3445).

With `no_mouse` set, `parse_cmd` leaves the cursor stale. `@aim` puts
the cell centre (768 c + 384) in `ConsoleWin` `mouse_coord_x/y`
(+0x518, +0x51c). `weather`, `river` and `road` read
`div_3_table[coord >> 6] >> 2` (item 3871).

For `say` outside the two dumps use mode 0 (`current_mode`,
`[Misc Logging]`). The console's `loglevel` changes only row 3.
`@logdetail` writes `game_log.details[mode][type]` at offset
`0xc0 + 36·mode + type` in `game_log`, the byte read by
`GameLog::check_accept@009309a0`. Use the `GameLogType` number for `type`,
e.g. `GLOG_TERRAIN` 0x1c. In run1495 the log showed `TERRAIN` 40 on frame 620
alone (item 3874).

### Order commands

`ISSUE_COMMANDS` in `tracer.c` pairs 30 plain names with byte counts by
`issue_guard.h` index. `issue_command` accepts 12 aliases with one
modifier each. The trailing space is required. Keep names in `tracer.c`
so `stamp.py` detects changes.

`issue_guard.h` checks each `CommandManager::issue_*` prologue. Under
`cover=1` it accepts the saved bytes only if the `jmp` targets the entry's
own stub. Before item 934, run314 refused all six orders with code 2.
`rondata::blind` runs `issue_guard_test.c`.

Plain orders use QUEUE_NEW (2) where a queue byte applies.
`tools/explore/test_issue_queue.py` checks the parser and runs
`queue_test.c` against `queue.h`.

- `@buildadd` and `@attackadd` append `@build` and `@attack` with
  QUEUE_LAST (1). See `Options::picked_spot@00721c40:527` for a site
  and `Console::execute_at_cursor`'s `local_3c` for an attack. In item 3448,
  run1069 queued a second site and run1070 queued an attack after
  `Group::action_gather`'s group move.
- `@formadd` and `@patroladd` append `@form` and `@patrol`.
  `issue_form@00941580` and `issue_patrol@00941800` take QUEUE_LAST as the final byte.
  `Group::action_form` skips insertion and appends a move to `get_loc_to`,
  the leader's newest destination, with `0x04` clear (item 3932).
- `@repairins` inserts at QUEUE_FIRST (0, item 3504).
  `@gatherpointadd` sets a separate append flag.

## Reading it

```sh
python3 tools/trace/report.py game/rontrace.log summary
python3 tools/trace/report.py game/rontrace.log draws 0          # every draw of sim-frame 0, named
python3 tools/trace/report.py game/rontrace.log sites setup 0 1  # folded by site, with counts
python3 tools/trace/report.py game/rontrace.log coverage 0 1 2 3 # functions entered per frame
python3 tools/trace/report.py game/rontrace.log calls 1477       # the proxied calls of one frame
python3 tools/trace/report.py game/rontrace.log functions        # every function, first frame
python3 tools/trace/report.py game/rontrace.log when Guy::init_real 2   # frames with >= 2 matching draws
python3 tools/trace/report.py game/rontrace.log blind docs/  # append more log paths as needed
```

For a large or compressed log, cut an inclusive frame window first.
Use a fresh output directory. `cut.py` streams `rontrace.log` or
`rontrace.log.zst` and links `rontrace.funcs` when available.

```sh
python3 tools/trace/cut.py TAKE_DIR 614 616 OUT_DIR
python3 tools/trace/report.py OUT_DIR/rontrace.log draws 614-616
```

- `summary` lists record counts. `sites` groups draws by caller.
  `coverage` lists entries by frame and `functions` lists first entries.
- `draws` recovers `Random::get` results from the pre-step seed by
  advancing the LCG once and applying the draw's scaling.
- `frames NAME|ADDR` (item 3973) identifies the evidence for each frame.
  Coverage gives **first entry only** outside `window=` and every entered
  frame inside. Hooks and proxies record every call while enabled. A draw
  site or caller on the ebp chain gives a lower bound. For a function
  with only a coverage stub and no draws, request a window. None of 196
  `cover=1` configs in `~/ron-golden` and `~/ron-data` on 2026-11-07 set
  one (run1542b header `-1..-2`).
- `refs` reads the executable (`report.py <exe> refs - < addresses`). It lists
  `rel32`, `rel8` and embedded addresses, checks jump sites against
  llvm-objdump and reports `dead` when none exist (item 940).

**Dating births.** Use `when` with a caller chain.
`when 'Guy::init_real<Unit::init<Objects::init_unit'`
lists candidate frames. Include the callers. On Great Lakes 6736,
`Guy::init_real` alone fires three times when an existing unit's guy
is re-initialised. The count is guys. One draw on Great Lakes 6762
and three draws on East Indies 15782 each correspond to **one unit**.
Confirm unit counts against the dump (`docs/ORACLE.md`, run77 and run78).

**Checking evidence.** `blind` lists cited `name@00xxxxxx` entries that
no supplied trace entered. Use these to plan behavioural checks.
The Rust reader `rondata::trace` (2026-08-26) checks draw sequences in
`#[test]` and `rondata --trace <log>` prints per-frame counts by site
(`docs/SYNC.md` §5, `docs/SCOUT.md` §12). Use `report.py` with the
external `INDEX.tsv` for address names.

**Matching frames.** `Game::frame` at `do_frame` entry is the sim-frame
in `docs/SYNC.md`. Log labels `FRAME n` are one ahead (`docs/ORACLE.md`,
“The frame label, settled”). Use `setup` for frame −1. Each FRAME
record contains the `game_random` word that `tools/gamelog/rngtrace.py`
uses to align the dump's checksum trace.

### Checksums and ranges

Set `RON_CHECKSUMS` with `--tracer-def RON_CHECKSUMS` to enable `checksums.h` (step H, item 4214).
The hook at `SyncLogger::logToMemory<unsigned_long_&>@00463930` takes
entry esp in place of arg0 and keeps returns inside
`CheckSums::check_all@00936560`. The `line` argument identifies 15 checksums
(0x1a units through 0x60 `script_run_time`) and 99 `total`. A frame or
value change writes four `K_CSUM` (13) records. `I_CSUM` (35) counts sets
and torn sets at detach. Trace frame `f` maps to logger block `f + 1`'s end
(run1577, 15/15 against records 3201 and 3202).

Add `RON_RANGES` for `rontrace.ranges` beside the executable (`ranges.h`,
step R, item 4248). `RNG_MASK` defaults to lines 0–7, units through leaders.
`RNG_FROM=<frame>` skips earlier sets. State S uses frame S − 1, so
start at S − 4 to investigate a difference at S (`docs/DECISIONS.md` entry 173 §4).
`RON_RANGES_CAP_MB` defaults to 20,480. In run1597, 24,000 frames used
5.7 GB (`docs/CHECKSUM.md` §25).

`check_all` opens a set. `CheckSum::walk_function@00936ff0` and zlib's
`adler32@005089d0` from `check_groups` pass entry esp to collect each
range's site, start, length and bytes. The checksum hook writes due sets.
`I_RNG` (36) reports at detach. `ranges.py` supports `summary`, `check`,
`slice` (packet `stream.tsv` and `values.tsv`) and `compare`. Rust readers
are `rondata::trace::checksums` and `rondata::trace::ranges`.
`rondata::blind` runs `checksums_test.c` and `ranges_test.c`.

### Optional probes

**Rendering.** `RON_CARD_PROBE` in `card.h` records `K_CARD` (40) over
`RON_CARD_LO..RON_CARD_HI` (3260–3300) for `RON_CARD_PASSES` passes.
`rondata::trace::card` reads each draw's `RenderState`, four constant
buffers, `mShaderOptions`, card arrays, executable frames and both texture
names (item 4165, run1566b).

At the first `do_frame` the probe resolves `d3dgl.dll` and checks prologues
for both `D3D11GLSys::render` sites, `begin_drawing` and `end_drawing`,
and `D3D11GLGraphicCard::get_internal_stream` and `release_internal_stream`.
Streamed vertices are dumped at release.

- `RON_CARD_STREAMS` keeps the drawn buffer range, indices and unbound
  draws' arrays (records 14–19, item 4386, run1681).
- `RON_CARD_POST` adds `D3D11ToneMapper::do_run`, `do_blur`, `do_blend`,
  `D3D11AntiAlias::run` and `D3D11GLSys::flip` during a logged pass.
  `CopyResource` and `Map` read staging textures into `post-NN.raw` beside
  the executable. Records 20–21 cover HDR, tone mapping, bloom ping and
  pong, pre-FXAA and presentation (item 4393, run1688).

**Dump timing.** Use `--dumptime N[,MASK]` or set `dumptime=1` in
`rontrace.cfg` for every frame, `2` for even frames (same stubs on odd
frames, clock off). `dumpsites=MASK` selects sites in hex. Without timing
enabled no timing stubs are installed. `dumptime.py <rontrace.log> [<gamelog>]`
prints the breakdown (item 3483).

`dumptime.h` uses code stubs, swapped import pointers, a shadow return
stack and `rdtsc` timestamps, with QPC once per frame. `I_DUMPCLOCK` 25
times the frame, `I_DUMPTIME` 26 and `I_DUMPEXCL` 27 time each site,
`I_DUMPSITE` 28 lists sites at attach and `I_DUMPCAL` 29 measures overhead.
The runner defaults to `--console-log 0` (`AllowLogs_ToConsole=0` in
rise.ini). Set `1` to restore `Log::say`'s `OutputDebugStringW` mirror,
which took 95% of a dumped frame (item 3497, run1101 and run1101k).

### Large files

`tools/gamelog/filerun.py` runs `split.py` at filing (DECISIONS 149 §1).
Above two billion bytes it splits `rontrace.ranges` into gigabyte pieces
with suffixes `.1`, `.2`, … after the first. `afsctool` skips files at
2^31 bytes. The script compresses `.part` files and verifies the combined
length and SHA-256 before renaming. Both range readers open them as one.

- `--check` prints length and digest. `--join` restores a single file.
- `--archive` processes records under `~/ron-golden`.
- `--dumps` applies the same rule to text dumps in `Logs` and the takes.
  The first piece keeps the dump name. Aliases link to the same pieces.
  `rondata::capture` and `tools/rubric_states.py` read them together
  (item 5034, `tools/explore/test_split.py`).

## Log format

32-byte header, then 32-byte records of eight little-endian u32:

| kind | a | b | c | d | e | f | g |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 HIT | function VA | thread id | | | | | frame |
| 7 CALL | site id | `this` | arg0 | arg1 | arg2 | arg3 | frame |
| 8 RET | site id | `eax` | arg4 | arg5 | arg6 | the byte behind arg7, or ~0 | frame |
| 1 `get()`, 3 `get(a,b)`, 4 `rand_real`, 6 `reseed` | caller (return address) | `Random*` | seed before | caller's caller | and its caller | arg0 (`a` for `get(a,b)`, the new seed for `reseed`) | frame |
| 2 FRAME | frame | `game_random` word | functions re-armed | `do_frame`'s caller | | | frame |
| 5 INFO | code | … | | | | | frame |

The header is `RONT`, version, image base, `.text` RVA and size, functions
listed, window lo, window hi. INFO codes: 1 attach, 2 hook-mismatch (the
prologue bytes were not the expected ones — the hook was refused), 3 hooked,
4 no function list, 5 VirtualProtect failed, 6 armed, 7 detach, 8 declined,
9 cmd, 10 cmd-noconsole, 11 cmds, 12 proxied (a call site was replaced:
rva, stub, argument count).

## Traps

- **The hooks are for this executable only.** Each carries the ten prologue
  bytes it expects and refuses on a mismatch (INFO 2). A different build
  needs its addresses re-read from its own PDB.
- **`Random::get` is not the only stepping site.** `MathUtilFuncSet::rand_real`
  inlines the LCG on `game_random`, and `NukeOut::init_shroom_fire` steps a
  local seed (graphics, not hooked). Four sites in `.text` carry the
  multiplier; a fifth would show up as a seed jump between consecutive draw
  records.
- **A `jmp` on a function entry that is not one** would corrupt data, and
  one whose first five bytes are a branch target from elsewhere would run
  a displacement as code. The list is Ghidra's function set with the PDB's
  names, all inside `.text`; `funcs.py` sweeps `.text` for branches into
  a displaced range and drops Ghidra's unnamed `FUN_` chunks, which are
  labels rather than entries, and names every exclusion in
  `rontrace.funcs.excluded.txt`. Import thunks are code and are armed like
  anything else.
- A function entered by two threads at once can be logged twice —
  harmless; the reader folds on the first record.
