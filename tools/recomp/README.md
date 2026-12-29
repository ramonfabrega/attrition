# tools/recomp — original functions as native C

A static recompiler for functions of `riseofnations.exe`, one C function per
original function, verified against the emulator rung (`tools/emu/callfn.py`)
row for row — on a seeded sweep, and on every object of a captured frame.
The findings and the measurements are in `docs/lab/RECOMP-REVIEW.md`.
Everything here takes an install path and generates under `target/recomp/`;
nothing from the install is committed.

    uv run tools/recomp/lift.py     <exe> 0046cff0 00688310 005de340 00420870 005ea390
    uv run tools/recomp/difftest.py <exe> diff
    uv run tools/recomp/difftest.py <exe> frame <frame-snapshot.bin> <typed-state.json> --table turn-speed-table.txt
    cargo test --release -p rondata --lib the_original_on_a_real_frame   # the kept table, by the fixture door
    uv run tools/recomp/scan.py     <exe> --docs docs

- `lift.py` — decodes each function (capstone, declared inline) and every
  function it calls directly, emits `lifted.c` against `rt/recomp.h`, and
  builds `librecomp.dylib` with clang. Integer and scalar-SSE subsets,
  `fs:` as a guest TIB, imports through the IAT as `rc_import`; an
  instruction outside the subsets stops it and names itself.
- `difftest.py` — `callfn.py`'s own sweep through unicorn and through the
  native build (`diff`; `sweep` prints the native table alone in
  `callfn.py`'s format), and `frame`: the lab's end-frame snapshot loaded
  into both machines, `GuyData::turn_speed` called on every guy of every
  active unit in both modes (`--table` writes each call's inputs and answer
  for the crate's port to assert), `Vector<float>::norm` on every guy's
  vector and on 1,088 chosen vectors, and `Unit::air_turn_speed` on every
  unit with 22 chosen banks — the float diff. The unicorn machine has the
  imports stubbed with the same semantics `rt/runtime.c` gives them.
- `difftest.py … run <snapshot> --entry <va> --this <va> --dump <va>+<n>` —
  one function on the packet in both machines (the same TEB as `fs:`, a
  fresh stack, the imports stubbed alike), the named memory compared byte
  for byte afterwards.
- `step4.py` — the explorer: a function on the packet under unicorn with
  `fs:` on the capturing thread's TEB and a stub table that answers the
  clock, heap and thread imports; reports what stopped it, what ran, the
  exact functions it called (and whether they lift), `--watch VA+N` for who
  writes a range and `--watch VA+OFF:LEN` for who writes a field (Loop 3280), `--find` for the instruction that first produces a
  value. Step 4 of the charter, and how item 327 was read. `--hook` prints
  six stack words since item 4305. **A dead run is counted on the stop
  line** (`stopped: the frame returned`, or `returned from` for a `--then`
  link), never on `eax` or a poked word, which a fault leaves as they stood
  (items 5429, 5435). A `--then` chain with a poked frame-increment stub
  between two passes runs two ticks on one packet (item 5443).
- `panels.py <install> <packet> <out.tsv>` — the buttons the original
  offers a selected building (item 4305, `docs/CLIENT_INPUT.md` §32.4):
  `BuildOut::make_options@00629ed0` under `step4.py` on every building of
  every slot, the console's `who` poked to the owner, each
  `Options::add@0072c290` read at its entry; one TSV row an add, under
  `~/ron-data/panels/`, which `the_panels_of_the_packets_on_disk` reads.
- `left_click.py <install> <packet> <out> --search X0,Y0,X1,Y1,STEP` —
  which object a left click picks (item 5441, `docs/CLIENT_INPUT.md` §91):
  `Console::left_click@007c3bc0(0, 0)` unstubbed under `step4.py` at every
  pixel of a grid, the walks' best read off the stack at a hook and the
  function sent to its epilogue there; a map per seat, which
  `input::tests`' `LEFT_CLICK_MAPS` holds. The goods' walk cannot run on
  any packet on disk (their volumes load lazily from XML no packet holds).
- `find_leader.py <install> <packet> <out.tsv>` — the voice a group answers
  in (item 5438, `docs/CLIENT_INPUT.md` §89): `GroupData::find_leader@0070ccb0`
  and `GroupData::play_sound@0070d060` under `step4.py` on the select group
  poked to each case's members, `play_sound_nonlocal` answering the object
  it was handed; one TSV row a group, which `audio::tests`' `FIND_LEADER_RUN1164` holds.
- `unit_levels.py <install> <packet> <out.tsv>` — each unit type's
  `military_level` and `age` in 288 lobbies (item 5728, `docs/RECGAME.md`
  §285.5): `Types::finalize_grafting@00669840` whole, the lobby's four bytes
  poked, on one machine a process (`box_walk.Rig`), eleven seconds. The table
  every battery's file is held to.
- `checksum.py` — the original's sync checksum on a packet (item 4060,
  `docs/CHECKSUM.md`): `CheckSums::check_all@00936560` entered under
  unicorn with its sync-logger calls answered, the fold and both Adler-32s
  hooked; prints the fifteen lines, holds them against a printed
  `CHECKSUM` record (`--gamelog --record`), and writes every range with
  its bytes (`--stream`), the ranges by owner and record leaf
  (`--ledger`) and the fifteen values (`--values`), all outside git.
- `get_position.py` — `GraphicPieces::get_position@0090b750` on a packet
  (packed SSE, so it does not lift): a piece's `AttachPos` entries and
  `RData +0x88` scale (`entries`), the non-pivot arm at every whole degree
  (`sweep`), and the pivot arm on every facing and turret step (`pivot`).
  How a release node's rows are read for `sim::launch` and `sim::pivot`
  (items 602, 1194, 1257).
- `fit_bay.py` — the `sim::launch::Bay` rows a `sweep` admits: the exact
  integer `(right, fwd)` region under `Bay::point`'s whole-degree turn and
  truncation, its centroid and `dz`, and `--check` for a given row (item
  3592; 3590's and 3591's scratch fitters before it).
- `snapshot.py` — the lab's `frame-snapshot-v1` stream as guest memory.
- `scan.py` — lifts and compiles every function a set of documents cites,
  and groups the failures by the instruction that stopped them.
- `image.py` — the PE's sections, imports and function table (the linker
  map; the PDB on request).
- `rt/recomp.h`, `rt/runtime.c` — the guest context, SSE semantics in x86's
  terms, a `PROT_NONE` reservation opened range by range, and the trap or
  fault that comes back as a message naming the guest address.
