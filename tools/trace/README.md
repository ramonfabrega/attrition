# `tools/trace/` — the draw-site trace and function coverage of the original

An in-process instrument for `riseofnations.exe` under Wine. It answers
three questions the loggers cannot:

- **Which function drew?** Every step of the game's LCG, with the caller's
  return address and two more frames of the `ebp` chain, the RNG it hit, the
  seed before the step, and the sim-frame. The dumps show a draw's *outcome*;
  this shows its *site*, which is the only way to place the draws that leave
  no outcome (`docs/SYNC.md` §6).
- **Which functions ran?** Function-entry coverage of the whole executable —
  every one of the 48,233 functions in the Ghidra export — cumulative over
  the run, and per frame inside a chosen window. Against the addresses the
  documents cite, that is the list of **mechanics no run has ever
  exercised**, i.e. the claims that rest on the reading alone.
- **What did a function answer?** A chosen function's arguments *and its
  return value*, over a window of frames. The dumps print state, a draw
  record prints a seed, an `int 3` prints that something ran; a function
  that computes a number and hands it back leaves none of the three.
  `PathFinder::calc_cost` is the first, and the reason this exists: a
  per-step cost dump the `PATHFINDER` gamelog category has no line for
  (`docs/PATHFINDER.md` §10).

How it is established, how it works and what it found is in
`docs/ORACLE.md`, "The draw-site trace and function coverage"; this file is
the how-to.

## Pieces

| file | role |
| --- | --- |
| `tracer.c` | `rontrace.dll`: freestanding 32-bit, kernel32 only, no CRT, no floats. Trampolines `Random::get` (both), `MathUtilFuncSet::rand_real`, `Random::reseed` and `Game::do_frame`; plants a `jmp` on every function entry to a stub of its own that records the entry and runs a copy of the displaced prologue (no exception, no restore — the entries are written once, at attach, and never again); **proxies** the `CALLS` sites so their arguments and answers are logged; runs `rontrace.cmd`'s cheat lines at the top of their frames through `ConsoleWin::parse_cmd`. |
| `kernel32.def` | the fourteen imports, stdcall-decorated for `llvm-dlltool -k` |
| `build.sh <install>` | clang (Homebrew LLVM) → `llvm-dlltool` → the pinned toolchain's `rust-lld -flavor link`; then `funcs.py` and `patch_exe.py`. Nothing to install. |
| `issue_guard.h` | the `@` issuer lines' table — each verb's `CommandManager::issue_*`, its shipped prologue — and the guard `tracer.c` runs before calling one. Under `cover=1` the guard reads the bytes the coverage `jmp` displaced from the table's copy, when that `jmp` lands on the entry's own stub, so issuer chapters record coverage (item 934; run314 refused all six with code 2 before it). `issue_guard_test.c` is its host test, run by `rondata::blind`. |
| `click.h` | the `@click`, `@rclick` and `@cursor` lines (item 3437): a mouse click through the game's own `SysMessageHandler` slots at the top of the line's frame, with the renderer's cached cursor pinned and the window procedure's own mouse events dropped (both by vftable copies, installed at the first frame only when a click line or `rontrace.cfg`'s `cursor=X,Y` asks). The click layer on the click-free pool: run1050 and run1051 are run1032's and run1033's driven games draw for draw. `INFO 21` is the pin, `INFO 20` each line. |
| `key.h` | the `@key <vk>` and `@char <c>` lines (item 3442): a keystroke through `SysMessageHandler::OnKey` (+0xc, down then up) or `OnChar` (+0x10), called from the shipped vftable at the top of the line's frame; no pin, nothing installed. Before the press it asks `KeyMap::lookup` (read-only, `on_key_down`'s own call) which action the key reaches in the options' mode. A key is bound per take by `unattended_capture.py --bindkey ACTION=VK` in the lane's staged profile. Modifiers are not sent (`GetKeyState` reads the untouched keyboard: none held). run1057: three formation keys, `process_form` on each. `INFO 22` each line. |
| `hold.h` | the `@hold <vk> <until-frame>` line (item 3502, parked 3442a): the key reads as down — `GetKeyState` answers 0x8000 — from the line's frame through `until-frame`. The executable's own USER32 `GetKeyState` import (IAT VA 0xac53e8, checked by name in its import directory) is pointed at the hook by the first `@hold` line and asks the real function outside a span; a capture with no `@hold` line never touches the slot. Every modifier the exe reads is that import (`OnKey`, `Options::exec`, `do_formation`, `do_rotate`, `Console::execute_at_cursor`). `INFO 31` each line, `INFO 32` the first held answer of a frame. |
| `tracer.c`'s `@dumpall` | (item 3445) the line's logger block is a whole dump: `game_log.do_dump_all` (+0x54, VA 0xeb13b4, the argument `begin_frame`/`end_frame` pass to `full_dump`) set at the top of the line's `do_frame` and put back at the next frame's top. Records it `I_DUMPALL` 23. The `dump_all` records no `[End Frame]` level prints: `HOTKEYGROUPS`, the leader options. run1065: the block it names and the next one's opening dump are whole (`groupdata_frames` 700, 701, 712, 713 in the receipt); two lines took its dump from run1063's 102.9 MB to 224.9 MB on the same window, about 30 MB a whole dump, and rngcmp against run864 finds no frame differing. |
| `tracer.c`'s `@aim` | (item 3871) `@aim <cx> <cy>` stores land cell (cx, cy)'s centre, 768 c + 384, into `ConsoleWin` `mouse_coord_x/y` (+0x518, +0x51c) at the top of the line's `do_frame`, so a `!` line after it on the same frame aims there: a `.cmd` line runs `parse_cmd` with `no_mouse` 1 and leaves the cursor stale, and `weather`, `river` and `road` read the cell as `div_3_table[coord >> 6] >> 2`. Records it `I_AIM` 33. |
| `tracer.c`'s `@logdetail` | (item 3874) `@logdetail <mode> <type> <level>` writes `game_log.details[mode][type]` (`game_log` +0xc0 + 36·mode + type, the byte `GameLog::check_accept@009309a0` reads) at the top of the line's `do_frame`, until a later line writes it again. A `say` outside the two dumps runs at `current_mode` 0, so mode 0 (`[Misc Logging]`) is the row a `.cmd` line's own `say`s are read against, and the console's `loglevel` writes row 3 only. `type` is the `GameLogType` (`GLOG_TERRAIN` 0x1c). Records `I_LOGDETAIL` 34 with the byte before. run1495: `TERRAIN` 40 on 620 alone. |
| `tracer.c`'s `@after <ms> <line>` | (item 3445) `<line>` (any `@` line, without its `@`) run from `Game::loop@00591570`'s entry the first time `<ms>` milliseconds have passed since its frame. In a solo game `Game::loop` skips `do_frame` while a modal window is up (the Game Menu, the Options window, a popup), so a frame-keyed line cannot reach a window its own click opened. The `Game::loop` hook (`K_LOOP`) is installed only when a command file has an `@after` line, so every other capture runs the instrument as before. Records `I_AFTER` 24 when it is queued and when it runs. run1065: the Game Menu → Options → a checkbox → OK → Return to Game. |
| `tracer.c`'s `@buildadd`, `@attackadd` | (item 3448) `@build` and `@attack` at QUEUE_LAST (1), the shift-click's queue: `Options::picked_spot@00721c40:527` for a site, `Console::execute_at_cursor`'s `local_3c` for an attack. run1069 queues a second site behind a builder's first; run1070 queues an attack behind the group move `Group::action_gather` gives soldiers. |
| `tracer.c` command parser | `ISSUE_COMMANDS` pairs the 30 plain spellings with byte counts by `issue_guard.h` index. `issue_command` accepts 12 additional spellings, each with one modifier. The space after the name is required. Keep the table in `tracer.c` so `stamp.py` detects spelling changes. |
| `queue.h`, `queue_test.c` | Plain queue arguments use QUEUE_NEW (2), shift uses QUEUE_LAST (1), and `@repairins` uses QUEUE_FIRST (0) for insertion (item 3504). `@gatherpointadd` sets a separate append flag. `tools/explore/test_issue_queue.py` runs the parser and queue tests on the host. |
| `card.h` | (item 4165) `RON_CARD_PROBE`: the device's state at each draw. At the first `do_frame` it asks the loader for `d3dgl.dll`'s base, checks each site's prologue and hooks `D3D11GLSys::render` (both), `begin_drawing`/`end_drawing` (a pass) and `D3D11GLGraphicCard::get_internal_stream`/`release_internal_stream` (the streamed vertices, dumped at release). Over `RON_CARD_LO..RON_CARD_HI` (3260–3300) and `RON_CARD_PASSES` passes each draw writes `K_CARD` (40) records: the `RenderState`, the four constant buffers, `mShaderOptions`, the card's arrays, the exe's frames and both stages' texture names. `rondata::trace::card` reads them. run1566b. Under `RON_CARD_STREAMS` (item 4386, run1681) each draw also keeps its bound buffer over the drawn range, its indices and, with no stream bound, the card's arrays (records 14–19). Under `RON_CARD_POST` (item 4393, run1688) a logged pass arms five more hooks (`D3D11ToneMapper::do_run`, `do_blur`, `do_blend`, `D3D11AntiAlias::run`, `D3D11GLSys::flip`), each copying its buffers back off the GPU (a staging texture, `CopyResource`, `Map`) into `post-NN.raw` beside the exe: the HDR buffer, the toned buffer, the bloom's ping and pong, the screen before FXAA and the screen presented (records 20–21). |
| `checksums.h`, `checksums_test.c` | (item 4214, step H) `RON_CHECKSUMS`: the original's fifteen checksums every frame. An entry hook on `SyncLogger::logToMemory<unsigned_long_&>@00463930` (its stub passes the entry's esp where the others pass arg0) keeps the calls whose return address is inside `CheckSums::check_all@00936560`, keys each by its `line` argument (0x1a units to 0x60 `script_run_time`, 99 `total`), and writes a set of four `K_CSUM` (13) records whenever the frame or any of the sixteen words moved; `I_CSUM` (35) at detach counts the sets and the torn ones. A set tagged trace frame `f` is logger block `f + 1`'s end record (run1577: 15 of 15 against records 3201 and 3202). `rondata::trace::checksums` reads it; `checksums_test.c` is its host test, run by `rondata::blind`. Staged with `--tracer-def RON_CHECKSUMS`; absent, nothing is hooked. |
| `ranges.h`, `ranges_test.c`, `ranges.py` | (item 4248, step R) `RON_RANGES`, beside `RON_CHECKSUMS`: every range the checksum's fold takes on lines 0 to 7 (units to leaders), every due set. Entry stubs on `CheckSums::check_all@00936560` (opens a set), `CheckSum::walk_function@00936ff0` and zlib's `adler32@005089d0` from `check_groups` (both pass the entry's esp) copy each range's site, start, length and bytes into the set's buffer; the checksum hook's due set writes it to `rontrace.ranges` beside the exe, capped at `RON_RANGES_CAP_MB` (20,480); `I_RNG` (36) at detach. `ranges.py` reads it (`summary`, `check`, `slice` to a packet's `stream.tsv`/`values.tsv`, `compare`); `rondata::trace::ranges` is the Rust reader; `ranges_test.c` is its host test, run by `rondata::blind`. run1597: 5.7 GB for 24,000 frames (`docs/CHECKSUM.md` §25). `RNG_MASK` picks the lines; `RNG_FROM=<frame>` writes no set before that frame (state S's set is frame S − 1), so a take that asks what parted on S starts at S − 4 (`docs/DECISIONS.md` entry 173 §4). |
| `split.py` | (DECISIONS 149 §1) a record past two billion bytes kept as `rontrace.ranges`, `.1`, `.2`, …, a gigabyte each, so the archive's `afsctool` compression takes it (it skips a file of 2^31 bytes). The pieces are written as `.part` files, compressed, read back, and renamed into place only when their concatenation has the record's length and SHA-256; `--check` prints those, `--join` is the undo, `--archive` takes every record under `~/ron-golden`. Both readers open the pieces as one; `tools/gamelog/filerun.py` runs it at filing. **`--dumps`** (item 5034) takes every text dump past the line in `Logs` and the takes, the first piece under the dump's name and each second name linked to the same pieces; `rondata::capture` and `tools/rubric_states.py` read them as one. Tests: `tools/explore/test_split.py`. |
| `tracer.c`'s `@formadd`, `@patroladd` | (item 3932) `@form` and `@patrol` at QUEUE_LAST (1), the shift-click: `issue_form@00941580` and `issue_patrol@00941800` take the byte last. `Group::action_form`'s QUEUE_LAST arm skips the insert and appends its move, with `0x04` clear, at `get_loc_to`, the leader's newest destination. |
| `dumptime.h`, `dumptime.py` | (item 3483) the dump clock: `rontrace.cfg`'s `dumptime=1` (every frame timed) or `2` (even frames, the odd ones running the same stubs with the clock off), `dumpsites=MASK` (hex, which sites). It times the gamelog's writers by a stub on each code site and a swapped pointer on each import, with a shadow return stack and `rdtsc` stamps; QPC is read once a frame. Records `I_DUMPCLOCK` 25, `I_DUMPTIME` 26 and `I_DUMPEXCL` 27 a site a frame, `I_DUMPSITE` 28 at attach and `I_DUMPCAL` 29 (the probe's price). Absent, nothing is installed. `dumptime.py <rontrace.log> [<gamelog>]` prints the split. The runner stages it with `--dumptime N[,MASK]`, and its default `--console-log 0` (item 3497; `1` opts out) writes rise.ini `AllowLogs_ToConsole=0`, which removes `Log::say`'s `OutputDebugStringW` mirror: 95 % of a dumped frame (run1101, run1101k). |
| `funcs.py` | `INDEX.tsv` + the executable → `rontrace.funcs`, the coverage table: one 52-byte record per entry with the displaced prologue (capstone, via `uv run`), its branches rewritten to rel32 with fixups for the DLL, and `rontrace.funcs.excluded.txt` beside it naming every entry coverage cannot take and why |
| `patch_exe.py` | `riseofnations.exe` → `riseofnations_trace.exe`: a copy with one added section carrying a copy of the import table plus one descriptor for `rontrace.dll`. The install's own exe is never modified. |
| `wow64bop.c`, `.def`, `.sh` | **not part of a trace** — the standalone that reproduced `cover=1`'s fault and, shape by shape, found what it is: a thread running `popad`/`popfd` or writing code while another thread is mid-syscall breaks that thread's 32→64 switch under free Wine on Apple Silicon. Its header lists every shape and its verdict; `docs/ORACLE.md`, "Coverage is back". |
| `report.py` | the reader: `summary`, `draws`, `sites`, `coverage`, `functions`, `blind`, and `refs`, which reads the executable instead of a trace: every `rel32`, `rel8` and embedded-address reference to a function, each jump site confirmed against llvm-objdump's listing, `dead` when there is none (`report.py <exe> refs - < addresses`; item 940). `draws` prints **the value each draw returned**: the record carries the seed *before* the step, so stepping the LCG once and applying `Random::get`'s scaling recovers an outcome no dump holds — a setup coin, a direction. `frames NAME|ADDR` (item 3973) prints every frame the trace holds one function on, and which source says so: a coverage record is the run's **first entry only** outside a `window=` (none of the 196 `cover=1` `rontrace.cfg`s under `~/ron-golden` and `~/ron-data` sets one on 2026-11-07 — run1542b's header reads `-1..-2`), every frame entered inside it; a hooked or proxied function's own records are every call; a draw made from it, or with it on the ebp chain, dates a frame it ran — a lower bound. "The frames a function ran" for a stub-only function that draws nothing needs a capture with `window=` over those frames. |

Everything staged lands in the install directory (`/game`, gitignored):
`rontrace.dll`, `rontrace.funcs`, `rontrace.cfg`, `riseofnations_trace.exe`,
and the output `rontrace.log`. None of it enters the repo — a trace is a list
of the user's executable's addresses.

## Running a trace

```sh
tools/trace/build.sh /path/to/game            # once, or after editing tracer.c
printf 'window=0-3\ncover=1\n' > /path/to/game/rontrace.cfg
wine --bottle ron --workdir /path/to/game --wait-children \
     /path/to/game/riseofnations_trace.exe -config check.ini -automation
```

Then the usual drive (`docs/ORACLE.md`, "Running a check: the recipe in one
place"): Solo Game → Quick Battle → Start, play the frames wanted, quit
through the in-game menu. The log flushes at every frame boundary, so a kill
loses at most the current frame.

`rontrace.cfg`:

- `window=LO-HI` — sim-frames (inclusive) at whose start every function is
  re-armed, giving a per-frame entered set for each. Outside the window the
  arming is one-shot from attach, so the cumulative set is still complete;
  each function's record carries the frame it was first entered on — so a
  trace with no window cannot say which later frames a function ran
  (`report.py frames` says which of its sources can).
- `cover=0` — draws only, no coverage stubs. Fast; use it when the question
  is only the stream. `cover=1` runs again on this machine since 2026-09-08
  (`docs/ORACLE.md`, "Coverage is back"): the stubs write nothing after
  attach and use no `popad`/`popfd`, the two things the falsifier showed
  break another thread's mode switch under free Wine. Every function call
  passes through its stub — a two-instruction fast path once the function
  is recorded and no window is open — so a coverage run is slower than a
  `cover=0` one; budget the frames.
- `callwin=LO-HI` — sim-frames over which the **proxied** sites log a record
  a call. Absent, nothing is patched and the run is byte-for-byte the
  instrument every capture up to run54 used, so leaving it out is how an
  earlier capture is reproduced.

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

## Reading it

```sh
tools/trace/report.py game/rontrace.log summary
tools/trace/report.py game/rontrace.log draws 0          # every draw of sim-frame 0, named
tools/trace/report.py game/rontrace.log sites setup 0 1  # folded by site, with counts
tools/trace/report.py game/rontrace.log coverage 0 1 2 3 # functions entered per frame
tools/trace/report.py game/rontrace.log calls 1477       # the proxied calls of one frame
tools/trace/report.py game/rontrace.log functions        # every function, first frame
tools/trace/report.py game/rontrace.log when Guy::init_real 2   # frames with >= 2 units born
tools/trace/report.py game/rontrace.log blind docs/ [more logs...]
```

There is a **second reader** since 2026-08-26, in Rust:
`rondata::trace` parses the same file, and `rondata --trace <log>` prints
the per-frame fold by site. It exists so a `#[test]` can assert a
mechanic's draw *sequence* against the original's without shelling out
(`docs/SYNC.md` §5, `docs/SCOUT.md` §12). It cannot name an address —
that needs `INDEX.tsv`, which is outside the repo — so `report.py` stays
the reader for anything a human is reading.

`when` is the verb for **dating an event across a whole run**, and it is
cheaper than any capture — `when 'Guy::init_real<Unit::init<Objects::init_unit'`
lists every frame on which something was created. Two things about it were
measured against dumps rather than assumed, and both cost a capture to learn
(`docs/ORACLE.md`, run77 and run78):

- **Give it the chain, not the site.** `Guy::init_real` alone fires three
  times on Great Lakes 6736, where no object count moves at all — an
  existing unit's guy being re-initialised. The two callers are what make
  the count mean a birth.
- **It counts guys, not units.** One draw at Great Lakes 6762 is one unit;
  three draws at East Indies 15782 are *also* one unit, with three models.
  So a count of three is a three-Archer squad on one map and a single unit
  on the other. The verb dates a birth; only a dump counts one.

Grep the trace before booking a run — and then check what the number means.

`blind` collects every `name@00xxxxxx` the documents cite, and lists the
ones no given trace entered. A cited function that no run has driven is a
claim with no behavioural check behind it — the list is the queue for the
next checks, not a verdict on the reading.

Frames are the original's `Game::frame` read at `do_frame` entry — sim-frames
as `docs/SYNC.md` counts them, not the log's `FRAME n` labels (which are
one ahead; `docs/ORACLE.md`, "The frame label, settled"). Records before the
first frame are the setup path (`setup`, frame −1). Every FRAME record also
carries `game_random`'s word at that moment, which is how a trace is aligned
with a dump's checksum trace (`tools/gamelog/rngtrace.py`).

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
