# The emulator rung — the original's functions, called

*Established 2026-09-01 in the tools lane (Fable, from the lore session's
spike charter). One session; measured where it could be, counted where it
could not. Confidence: high on what was run, and section 6 lists the rest.*

The oracle ladder had static reading, the loggers' per-frame dumps, the
draw-site trace, and — since run55 — the call proxies, which log the
arguments and the answer of a named function **for the calls the game
happened to make**. This rung is the other half of that: enter a function
of the shipped executable with arguments *we* chose, outside the game, and
put its answer beside this crate's. It reaches what no capture's arguments
reach — the ends of a range, a sign, a width — and the first run found one.

## 1. What it is

`tools/emu/callfn.py`, run as `uv run tools/emu/callfn.py …` — the one
third-party Python package under `tools/`, `unicorn`, is declared inline in
the script (PEP 723) and resolved by `uv` (a wheel; six seconds, nothing
installed into the repository). It maps the executable's
sections at their preferred base — the bottle does not relocate it either;
`tools/trace` assumes `0x400000` throughout — resolves no import, builds a
stack with the arguments and a sentinel return address, enters the function,
and reads `eax` at the sentinel. An access to unmapped memory stops the run
and names the address, which is the price list for the next rung: the state
a function reads that this script did not lay out.

`sweep` prints one row per call, `<name> <args…> -> <eax>`, over a seeded
sweep; `crates/sim/src/movement/path.rs`'s
`the_emulated_original_agrees_on_every_row` reads that table — from
`$RON_EMU_TABLE`, or by running the script against the install — and
asserts every row against this crate. The table stays outside the
repository, like the captures: it is derived from the user's own executable.

### 1.1 The sweeps' cache and receipt (2026-10-19)

Every sweep test reaches the emulator through one door,
`crates/sim/src/sweep/support.rs`'s `emu_rows(script)`, and that door now
caches. A run is keyed on the SHA-256 of a short text naming the
executable's SHA-256, the script's, each shared module's name and
SHA-256 — every `tools/emu/*.py` that is not a `sweep_*.py`
(conservatively: every library a script can reach), plus each
`sweep_*.py` the script imports, transitively — and the argument list.
No path enters the key: moving the install or the checkout keeps every
entry, and a changed byte in any input is a miss.

The cache is `~/Library/Caches/attrition/emu-cache/<key>.rows`, shared by
every worktree since the key holds no path (`RON_EMU_CACHE_DIR` moves it; `RON_EMU_CACHE=off` bypasses it; a result over `RON_EMU_CACHE_MAX_BYTES`, 16 MiB by default, is stored gzip-compressed as `<key>.rows.gz`, the same text inside — 136 of 1,523 entries held 20 of 22 GiB raw after one gate, and storing none of them left 273 sweeps re-running `uv` and unicorn on every gate, 98 % of the sim crate's lane-gate minutes (Loop 3777); the rows are hex text and pack about five to one). A file is the receipt as `#` lines —
the key, the executable's path and hash, the script's and each module's
name and hash, the date, `uv --version`, the Python `tools/emu`'s project runs,
the row count, `# end` — then the rows verbatim; the header is stripped
before the rows are returned, so no test sees it. A hit skips `uv`; a
miss runs and writes through a temporary file and a rename; an entry
that cannot be read whole (a cut or corrupt gzip stream) is a miss. At
most `RON_EMU_BIG_ROWS` (2) over-cap results are live in a test binary at
once — the place is a thread's, given back when its test ends — because
warm hits all landed in the same seconds and the sixty-third pass's whole
gate was killed on `sweep_u_z` at 4,110 MiB of a 4,096 limit. With no
install or no `uv` the test skips and says so, as before.

`RON_VERIFY_EMU=1` runs the script on a hit as well and panics with the
first line the cached and fresh rows part on; the cached copy is streamed
against the fresh rows, never held beside them. The whole gate sets it
beside `RON_VERIFY_ORACLE` (`tools/release_gate.py`), so every hit is
proven against a fresh run on that schedule. `tools/emu_receipts.py`
lists the receipts as a table; `--verify` re-hashes each receipt's inputs
as they are on disk now, rebuilds the key text (the same literal is pinned
by both sides' tests), and exits 1 naming each stale entry and why.

**An `obj with windows` sweep is a row, not a script** (item 3731). The
1,109 such scripts were one template body under a block of constants; the
body is now `tools/emu/sweep_obj.py`, each sweep's constants (those that
differ from its defaults, its seed and row count) one line of
`tools/emu/sweep_obj.tsv`, and a test runs `emu_obj("<snake>")`, which
hands the driver the row itself — so the key's argument list is the row,
and an edited row is a miss for that sweep alone. A script was converted
only where the driver printed its rows byte for byte: 1,076 of 1,109; the
31 that part (older templates drew in another order) stay scripts. The
driver's name keeps the `sweep_` prefix so it is no shared module and no
other script's key moved. `tools/sweep_gen.py obj` writes the row; the
plain `obj` (no window) and every other shape still write a script.
`emu_receipts.py --prune` deletes what `--verify` calls stale, a driver
run whose row the table no longer holds among them.

A miss runs `uv run --locked --project tools/emu python <script>` (item
3354): one `tools/emu/.venv` a worktree, made by `uv` on the first run
from `tools/emu/pyproject.toml` and its `uv.lock`. A bare `uv run
<script>` builds a PEP 723 environment keyed on the script's *path* — the
same script from a second directory got a second environment, an edited
copy at one path kept its first (uv 0.11.16, measured 2026-10-20) — so
every worktree built one per sweep script, 358,890 of them in
`~/.cache/uv/environments-v2` that day. The scripts keep their inline
metadata for a person's bare `uv run`, and
`tools/explore/test_emu_env.py` holds the two declarations equal. The
project's files are not `.py` and key nothing: no cache entry moved.

## 2. What it costs, measured

| function | state to synthesize | cost |
|---|---|---|
| `vector_dist@0046cff0` (ecx, edx) | none | 3,516 calls of it and `get_estimate` in 0.17 s, script load included |
| `get_estimate@00688310` (`ret 0x24`: two 16-byte `PathData` and a step) | none | as above |
| `GuyData::turn_speed@005de340` — read, not built | `units`' per-player band (stride `0x1c`, pointer array at `+0x10` indexed by `o`) → the unit → its type at `+0x18` (`+0x2c4` turn rate, `+0x304` guy count), the unit's masks at `+0x68`; `GameAccessConst::constantsc` (`+0x8`, `+0xc`); eight `GuyData` fields | about twelve fields, each an offset the type stream gives: an hour for one function, and `crates/sim`'s port already takes a flattened view of exactly these |
| `GroupData::get_stance_option@0070bab0` | the above, plus `malloc`/`free` and a vtable call | an import stub per DLL entry, and the object graph |

So the rung is free for a pure function, an hour per function for one
that reads a singleton chain, and a small PE loader's worth of import stubs
before anything that allocates. The Rust binding for unicorn was not
earned: the script is the tool, and the test shells out to it under the
same skip-if-absent rule the captures use.

## 3. The first target, and what it found

Two pure functions with ports in `crates/sim`: `vector_dist`, the integer
hypotenuse every distance in the simulation goes through, and the A*
heuristic `get_estimate`. The sweep is the fourteen edge values
`0, 1, 2, 3, 46340, 46341, 59999, 60000, 60001, 65535, 65536, 100000,
153600, 200000` crossed with themselves, plus 2,000 seeded random pairs at
three ranges, and 400 of those pairs through the estimate at each of the
three steps.

**The catch.** The original computes `hi + lo² / (2·hi)` in `unsigned`;
`world::vector_dist` squared `lo` in `i32`, which passes `i32::MAX` from
`lo = 46341` — a debug panic, or a wrapped, wrong distance in release —
where the original's own guard on that product only starts at 60,000. For
`(59999, 59999)` the original answers 89998 and this crate did not answer
at all. Fixed in `world.rs` the same day, in `u32`, as the original does
it. **No score moves**: the captured maps are 60 cells square (46,080
units), and the shortest leg of a diagonal on them never reaches 46,341.
A larger map reaches it; `docs/ATTRITION.md`'s paragraph on the guard was
rewritten, since it had called the branch unreachable "in tiles".

It is the recurring bug shape in miniature — the arithmetic was read
correctly and the *width* was not — and it is the kind a diff against a
capture cannot find, because no capture's arguments go there.

## 4. The blind list, re-read from the image

The charter's premise was that counter 2 — the cited functions no traced
run has entered, **97 of 659** on 2026-09-01 over 45 traces — shrinks under
emulation. Two scans over the image say what the list is made of:

- **15 are dead.** No `call`, no `jmp`, and no embedded copy of the address
  at any byte offset of any section — so no vtable, no dispatch table, no
  `push imm32`. Nothing can enter them, and no capture ever will:
  `Setup::init_wild_life@005aac70`, `Setup::build_leader@005abc70`,
  `UnitData::can_gather@00608850`, `UnitData::turn_speed@0060a600`,
  `Build::add_attack_order@00622ce0`, `Build::update_max_gatherers@00623310`,
  `BuildData::max_gatherers@00630590`, `BuildType::set_domain@00633390`,
  `ObjectsData::find_dock@0065cfd0`, `PathFinder::find_wpath_army@00683730`,
  `PathFinderData::get_estimate@00688310`, `World::set_gathered_at@006b46b0`,
  `LeaderData::locked_transport@006d5230`, `LeaderData::is_human@006ec170`,
  and `cos_table@00a469f0`, ~~which is data~~ which is code, a two-instruction
  thunk into `sin_table` (item 940's listing). `get_estimate` and `turn_speed`
  are the pattern: the body the document read is a standalone copy the
  linker kept, and the live copy is inlined in the caller — four times in
  `PathFinder::astar_path@00683770`, and as `GuyData::turn_speed@005de340`.
  A document that cites one of these cites code the game does not run;
  whether the inlined copy says the same thing is a separate reading, and
  `docs/ORDERS.md` already made that distinction for `MoveOrder::is_fleeing`.
- **12 are reached only through a pointer** — the order classes' virtual
  `clear`/`get_type`, `Build::finished`, `MapGrass::make_continents`, and
  the six `ScenarioFuncSet` script functions plus `rand_real`, which sit in
  the script interpreter's table and run when a script names them.
- **The other 70 are call-reachable**, and nearly all are the order and
  command handlers of things no capture has yet ordered — garrison, board,
  patrol, follow, repair, group attack, formation and stance changes. They
  come as families: one garrison order lights `process_*`, `add_*_order`,
  `do_*` and `Group::action_*` together. That is the targeted-capture plan
  entry 29 already names, and an emulator would need the unit, its order
  list, the group and the world synthesized to enter any of them.

So the emulator does not move counter 2 at all, and the counter has a
floor of 15 that no instrument moves: ~~it belongs in the enumerated,
deliberately accepted residue that `docs/DECISIONS.md` entry 29 describes.
The dead-scan is `tools/emu/`'s second product once it is reached again.~~
**It is there** (item 940, 2026-09-27): all fifteen, re-scanned dead, are
rows of `rondata::blind::RESIDUE`, along with the fourteen items 935 and 940
found (29). The dead-scan is `tools/trace/report.py <exe> refs`, not a
`tools/emu/` product. It also confirms each jump site against the
listing, and a test re-scans every "no reference" row against the install
(`docs/CENSUS.md`, "The blind list, 2026-09-27, item 940").

## 5. The verdict on the charter

**Reshaped, and kept small.** The interactive rung the charter asked for
mostly exists since run55: the proxies answer "what did this function
return" for anything a run reaches, in the game's own state. What
emulation adds is the choice of arguments, and that is worth exactly what
section 3 shows — a fixture rung for pure and near-pure functions, run as
a test — and no more: it does not read singletons for free, and it cannot
shrink a counter whose remaining entries are stateful handlers or dead
bodies. Not booked, with the reason: a PE loader with import stubs and a
Rust binding (nothing in the queue needs a function that allocates);
Ghidra's P-code emulator (unicorn under `uv` costs six seconds and needs
no project lock); an in-process Frida gadget (`tools/trace` already
patches the live process and proxies calls — a gadget would be a second
tool for the same job).

**What would earn the next reach:** a queue item whose open question is
the answer of a *pure* function over a range — a cost table, a damage
formula, a metric — where the reader's arithmetic is trusted and the width
or the sign is not. Add the function's address, convention and arity to
the script, sweep, assert.

## 6. What is not established

- `turn_speed`'s cost is a count of fields, not a build.
- The dead-scan finds a `call`/`jmp rel32` and any embedded 32-bit address.
  A target computed at run time (`base + index × size`) would escape it;
  MSVC does not emit function addresses that way, and every table-dispatched
  function on the list did show up as an embedded address.
- The sweep covers two functions and two calling shapes (register pair and
  `__thiscall` with a stack frame). A third shape graduates the encoding
  into a table like `tracer.c`'s `CALLS`.
- `dx = i32::MIN` is not swept: `i32::abs` panics there and the original
  returns arithmetic on `0x80000000`; no world coordinate reaches it.
- Whether the 60,000-unit guard is reachable on the largest map size the
  original ships — 78 cells on one leg — was not checked against the map
  tables.
- A hooked callee leaves `ecx` as the hook defines it, and the original's
  `extraout_ECX` consumers read it: `Tribes::walk_data@006efb20`,
  `Lands::walk_data@0067e700` and `Herds::walk_data@00741d50` each call the
  walker's slot 4 and hand `Array::walk_data` whatever `ecx` that callee
  left, so a stub that does not set `ecx` pins the harness's choice, not the
  original's. No `Harness.stub` variant sets it yet (the parked archive's
  row 1922, moved here when the parked file went: `docs/DECISIONS.md` entry
  125).

## 7. Coverage

Diff-backed, by the emulated original itself: every row of the sweep, on
every `cargo test` run with the install present. Reading-only: the
classification of the 70 call-reachable functions into families (the names
say it; the traces of the next targeted capture will). The dead list is
neither: it is a fact about the image's bytes, re-derivable by
~~`emu-dead-scan` and pinned nowhere yet — pinning it as the floor of counter
2 is the queue item this document leaves for the main loop~~
`report.py … refs`, and pinned in `rondata::blind::RESIDUE` (item 940).

## 8. The packet rung, and the native twin (2026-09-23)

Two lab rungs merged on the eleventh Fable pass (`docs/DECISIONS.md` 47
§8; the evidence is `docs/lab/TYPED-STATE-REVIEW.md` and
`docs/lab/RECOMP-REVIEW.md`, and neither is re-derived here). They answer
the hour of synthesized state §2 prices: instead of building a singleton's
state by hand, take the original's.

**The packet.** A `RON_STATE_FRAME` build of the tracer
(`tools/trace/tracer.c`, mutually exclusive with the restore probe by
`#error`) copies the process's private data and main-image data at one
frame boundary — the logger's own `end_frame` and the `do_frame`
continuation after it — through `tools/explore/frame_snapshot.py`, which
demands the receipt, both hooks and the logger-return check.
`tools/explore/frame_state.py` decodes it through the PDB and RTTI;
`tools/recomp/snapshot.py` maps it as guest memory. Measured on the one
packet taken (Great Lakes, logger frame 11,186): 221 s launch to restore
on a narrow logging window, 843 MB, 177 ranges, 250 ms to copy, 5.5 s to
decode warm; 516,369 of 602,211 printed occurrences agree with the logger,
every observed `GUY` record whole, and the terrain's exact single bits.
Not established by it: atomicity across threads, logger parity, live
allocation coverage. **`Game::do_frame` is not enterable on a packet**
(items 680 and 1014, parked 685): the plan copies the process's private
data and not the game thread's stack, and the first call faults on a
renderer object outside the packet, so `step4.py`'s default entry is
unusable and a brief names the function it enters — `think_scout`,
`compare_target` — which both items did. **A packet of a pair past the
first carries its lobby field**: `unattended_capture.py --profile
KEY=N`, the queue lane's `profile:` key. ~~**A packet at frame N is after tick N−1's
decision**; the frame to take is the one before the divergence.~~ **The
frame to take is the word itself, read as a logger frame** (item 597,
parked 605, the twelfth pass): a packet at logger frame N is the state
after trace tick N−1, so the decision the word's tick makes is still
ahead of it. 597's Mine is first printed on block 10583, its placement is
tick 10582, and the packet that holds the state before it is
`RON_STATE_FRAME=10582` — not the 10581 "the frame before" named, which
would have left tick 10581 to emulate. The block where the placed thing
first appears settles it. **A word whose decision was made on an earlier
tick takes its packet at the decision's** (parked 1101, the nineteenth
pass): item 1089's word was 5105 and the target it turned on was chosen
on 5066, so run400 was taken at 5066 with the commander's word; the
brief names the tick and what was decided on it. Three packets since (run144, run147, run150):
76–221 s and 819–843 MB each. It is a second game on the single capture
lane, serialized with the loop's captures, and disk holds about a hundred
of them.

**A function on the packet.** `tools/recomp/step4.py` runs one function
on the packet under unicorn — the capturing thread's TEB as `fs:`, the
clock, heap and thread imports stubbed — and reports what it called,
`--watch VA+N` who writes N bytes, `--watch VA+OFF:LEN` who writes a field (a bare `+N` past 0x20 is refused, Loop 3280), `--find` the instruction that first
produces a value, `--poke ADDR=HEXBYTES` bytes written into the packet
before the entry (1845's `game->frame`) and `--hook ADDR[:CAP]` the
registers and the stack top each time an address is reached (1738's
hand-written `s4h.py`; parked 1869, the thirtieth pass;
`tools/recomp/flags.py` holds the flags). A float argument in an xmm
register goes in through `callfn.Machine.call(…, xmm={1:
sweeplib.xmm_bits(0.5)})` (parked 1867). **A projectile's blow is
`Objects::inc_time`'s, never `Objects::process_all`'s** (item 4792,
run1853): `--entry 65dce0` ran 5.6 M instructions and reached no
`do_damage`; `--entry 65db70` delivers it through `Ammo::inc_time`, and
`--entry 65dce0 --then 65db70` runs the tick's two halves on one machine
(item 4836). That entry wants `--poke 97fb30=31C0C3` (`SoundRef::play`
reads an unmapped device), `--poke 704990=31C0C22C00`
(`Group::action_move_near` reads a null `fs:0x2c`; it moves the groups
only) and, where a building closes, `--poke 63c580=31C0C21800`
(`BuildType::place_roads`, the same read). An item that books a packet
for an alarm or a hit reads `do_damage`'s caller first. **A field two
packets show equal may still be written inside the tick between them**
(item 4823, run1856): two armies' fields read equal over 5183..5188 and
the write sat in the join's own tick, in `Objects::process_all`, before
the joiner came out; a packet at the event's frame with `--entry 6f3b00
--then 65dce0` and a `--watch` on the fields named it in one run. That is how item 327's formula was read: `create_units`
to its return, 438k instructions, the `idiv` and the `sar` named, forty
minutes from brief to formula. It is the move that earns the rung a
booking, inside a booked item (571 first), never a frame.

**The native twin.** `tools/recomp/lift.py` turns a function and its
direct callees into C — the integer and scalar-SSE subsets, `fs:` as the
guest TIB, imports through the IAT — and `difftest.py` diffs it row for
row against unicorn on `callfn.py`'s own sweep and on every object of a
packet. Verified: 3,516 sweep rows; `turn_speed` on 268 guys, asserted by
`crates/sim/src/movement.rs`'s `RON_TURN_TABLE` test (skips without the
table); `norm` bit-exact on 1,088 chosen vectors and `air_turn_speed`'s
truncation on 5,715 banks; `create_units` and 264 callees reproducing the
original's `LeaderData` byte for byte. 741 of 771 cited functions lift;
packed SSE, `lock` and x87 stop it. **Where the lift refuses, the float
oracle runs under unicorn on the packet instead** (`step4.py`; item 603,
parked 612): `get_position` and `set_attack` are packed-SSE, so the
pivot's 361 degrees were swept under unicorn on run147's packet and
agreed with `sim::pivot` at a 400× margin — slower per input, the same
answer, no lift to keep. Native is 5–9 ms against unicorn's
22–43 ms on the sweep, both behind `uv`'s six-second start — the twin
pays for a float residue on chosen inputs, not for speed.

**What they are not.** Not the logger (24,000 packets would be 20 TB),
not an answer to "why did it diverge" (the draw stream's), and not a
source: lifted C and packets live under `target/` and `~/ron-data/`,
generated from the user's install, and are read the way the decompiler
is read.
