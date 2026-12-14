# The recorded game: the `.rcx` container

`docs/ORACLE.md` Part 1 derived the recorded-game container's shape from the
symbols in 2026-08-20 and deliberately stopped short of a reader, because a
reader written against no sample cannot be wrong in any detectable way. The
sample now exists — `ron.heavengames.com`'s downloads section, fileid 2170,
the one recording there that names EE, saved under the gitignored
`game/external-recgames/` — and this document is the full walk, read from the
decompile and checked byte-for-byte against that file.

**How this was established.** Every function named here was read in the
Ghidra export (`~/ghidra-projects/decomp`, outside the repo): `RecordGame::read_header` /
`write_header` (0x953710 / 0x952a50), `read_package` / `write_package`
(0x952d90 / 0x952fb0), `read_random_game_info` / `write_random_game_info`
(0x9533e0 / 0x9534e0), `read_rules` / `write_rules`, `init_playback`,
`Game::run_playback` (0x586ea0) and the setup stretch of `Game::run`
(0x584590) for the sequencing, `Game::walk_data` (0x589600),
`GameInfo::walk_data` (0x5d6570), `Game::walk_rules_data` (0x589550),
`Types::walk_rules_data` (0x669800), `Balance::walk_rules_data` (0x582cc0),
`String::walk_data` (0xa1b2d0), and the four `DataWalk` primitives
(`LoadGame`/`SaveGame` `walk_function` / `walk_test`). Struct offsets are the
PDB's, via `types.txt`. The sample file is a **2017-build** recording
(`00.2017.08.2100`) read against a **2024-build** decompile (`00.2024.06.20`
is in this install's executable); everywhere the two could disagree is flagged
below.

**Confidence.** High throughout the parsed stretch: the wire protocol (three
short primitives read end to end), the package record (unchanged since the
first reading), the section order (two call sites), and the whole header are
verified against the sample by the reader in `crates/rondata/src/recgame.rs`
— every byte between the gzip header and end of file is accounted for, and
the embedded combat table equals the composed one cell for cell (§6), which
a misaligned parse could not survive. The Types stretch of the rules section
is *not derived* — it is skipped by landmark (§4.2).

## 1. The container

- **Extension `.rcx`**, filename from `String::time_stamp` in the profile's
  recorded-games directory (`PlayerProfile::get_record_game_directory`;
  `init_record` mkdirs it). The extension's literal text lives in the
  runtime string table, so it is known from the sample, not the symbols.
- **A finished `.rcx` is a bare gzip stream — but it is not written that
  way.** ~~The shipped recording path opens the gzip arm.~~ Corrected by the
  second reading: `File::open`'s mode word is a bitmask (bit 0 set → zlib
  via `gz_open_unicode`, clear → stdio via `_wfsopen`), and
  `write_header` opens mode **2** — plain stdio — so the game records
  **uncompressed** for the whole match. `finalize` (0x952b40) then opens
  `recordgame.tmp` in mode **3** (zlib write), streams the raw file through
  it via `Filemap` + `File::write` (which routes to `gzwrite`), removes the
  raw file and renames the tmp over it — or just deletes everything if
  `empty` never cleared. `read_header` opens mode **1** (zlib read).
  **Consequence:** a recording whose game crashed before finalize is the
  same record, raw — a reader should sniff `1f 8b` rather than assume gzip.
  Two of this install's recordings are exactly that, and both stop
  mid-record (§8.1).
  The sample is finalized: 199,968 bytes compressed, 1,676,994 decompressed.
- Everything below describes the **decompressed** stream. All integers are
  little-endian. There is no framing beyond the walk itself: the format is
  the flattened object graph, so the struct layouts *are* the format.

## 2. The three wire primitives

Everything in the header and rules is written by exactly three operations:

| primitive | bytes | meaning |
| --- | --- | --- |
| `walk_function(begin, end)` | `end - begin` | raw memcpy of a struct range, as laid out in memory |
| `walk_test(name)` | 1 | section marker: the low byte of the section-name `String`'s **case-insensitive** hash (`hash_value_insensitive` at both use sites; the second reading settled the field the generate-side garble left open). On mismatch the reader (`LoadGame::walk_test`) reports "Error loading section, probably in *last section*" at severity 3 — **a warning; it keeps reading** |
| `String::walk_data` | 4 + 2·n | `u32` character count, then n UTF-16LE code units, no terminator; count 0 = empty string, nothing follows |

The section names live in the runtime string table (`int_str_array`), so the
marker values are not derivable from literals; the observed bytes are recorded
in §3/§4 and pinned by the reader. `DataWalk::checksum` gates a few
alternative branches in the walkers but is 0 for the recording paths.

## 3. The header

Written by `write_header` = `Game::walk_data(SaveGame)` then
`String::walk_data(info.save_name)`. In stream order:

### 3.1 Game → GameInfo

| bytes | content | sample |
| --- | --- | --- |
| 1 | marker, Game section | `0x16` |
| 1 | marker, GameInfo section | `0x42` |
| 4 + 2n | version string, literally `"(Version: <v>)"` — built from `Version::get_string` wrapped in localized parens | 26 chars, `(Version: 00.2017.08.2100)` |
| 4 | `GameInfo.version` (+0x00) | |
| 16 | +0x04..+0x14: `seed`, `checksum_deep`, `checksum_window_size`, `checksum_failure_threshold` | seed `0x144bd480` |
| 4 | +0x14 `flags` | |
| 29 | +0x18..+0x35, walked one byte at a time — the lobby options, named by `GameInfo_u_24_s_0`: `team_style, map_style, map_size, players, max_observers, game_speed, game_rules, difficulty, starting_town, starting_resources, starting_resources2, tech_cost, reveal_map, pop_limit, rush_rules, cannon_times, starting_technology, starting_technology2, ending_technology, elimination, victory, wonderwin, score_goal, popwin, time_limit, chairs, econwin, scenario_type, script_type` | sample: `difficulty = 5` — the Toughest the uploader promised; the per-player `diff` byte below stays 2 |
| 1 | +0x35..+0x36: `mods` | |

### 3.2 The eight player records

For each of the 8 lobby slots (`GameInfo.player[n]`, stride 0x8c):

| bytes | content |
| --- | --- |
| 1 | marker, player section (`0x0f` in the sample) |
| 2 | `Player.flags` (+0x30) |
| 0x39 | **only if `flags & 1`** (slot active): Player +0x00..+0x39 raw — the ten `synced_*` counters, `caravan_frame`, `pop_cap_frame`, then `flags`(u16), `tribe`, `who`, `team`, `handicap`, `play`, `pauses`, `diff` |
| 4 + 2n | only if active: `Player.name` (+0x40) |

`platform`/`platformID`/`net_player`/the `accum_*` bytes are not walked.
`Player::walk_data` (0x6ee2d0) is the same code un-inlined and is the cleaner
authority; note `flags` rides the wire **twice** per active slot — once alone,
once inside the 0x39-byte block.

### 3.3 The GameInfo tail — version-forked

`sGameSaveVersion` selects the branch; `Game::run_playback` **forces it to
0x10** before `read_header` in this build, so the 2024 reader always takes
the second row. The sample file parses under it, so the 2017 writer used the
same layout (or one byte-compatible with it for an empty-mod game).

| `sGameSaveVersion` | layout |
| --- | --- |
| < 0x10 | four Strings: `scenario_script` (+0x4f4), `scenario_path` (+0x508), `scenario_dir` (+0x51c), mod path |
| ≥ 0x10 | `u64` workshop-mod id, `scenario_script`, `scenario_path`, the resolved scenario/mod dir String, `u64` dropdown-mod id, dropdown-mod dir String |

On read, the two workshop ids drive Steam-Workshop mod resolution
(subscribe-now, error popups); the strings land in the fields named.

### 3.4 The Game fields and save_name

| bytes | content |
| --- | --- |
| 0x194 | `Game` +0x550..+0x6e4 raw: `frame` first, then the run-state stretch up to `balance` |
| 8 | `semaphore` (BitMask<256>) +0x00..+0x08: `bits`, `size` |
| `size` | the semaphore mask bytes (32 in practice) |
| 4 | `graphic_tick` (+0x844..+0x848) |
| 4 + 2n | `info.save_name` — **empty for a random-map recording**; non-empty means a scenario/saved-game recording, which changes §4's gating |

## 4. After the header

Sequencing is in `Game::run`'s setup: **[CtW header] → [embedded save] →
random-game info → rules → packages**. The two bracketed sections, absent
from the sample and from any standard random-map recording (second reading):

- **CtW** (`semaphore.ptr[2] & 2`): `write_ctw_header` runs
  `ConquestGame::walk_data` under a fresh walker. Unread further, with the
  rest of CtW.
- **Embedded save** (`save_name` non-empty): `write_save_game` is not a walk
  at all — it opens the named save file and copies it into the stream **one
  byte at a time to EOF, with no length prefix**, so a scenario recording
  cannot be skipped past without knowing the save format's own structure.

### 4.1 The random-game info blob

`write_random_game_info`: for each lobby slot with `flags & 1` and `who < 8`,
1 byte (`Player.team`) + 4 bytes (a leader-table field at
`leaders[who * 0x6eec] + 0x39c` — **the leader's rolled nation**: in the
sample the five values are exactly the five slots' `tribe`s, in `who` order);
then 4 bytes once (`World` +0x30). Total `5 × active + 4`. **The playback side reads this blob into a
malloc'd buffer and frees it unused** (`read_random_game_info`) — everything
it duplicates already arrived inside GameInfo, so a reader can treat it as
skip-only. The sample: 5 active players → 29 bytes.

### 4.2 The rules section

`write_rules` = `Game::walk_rules_data`. The recording embeds the **loaded
rules tables**, so playback does not trust the install's XML:

1. 1 byte: rules section marker.
2. `Types::walk_rules_data`: 806 type objects (`types.list`, 0xc98/4), each
   dispatching its own virtual `walk_rules_data` (vtable +0xc4). The second
   reading derived the **per-class grammar**: every record opens with 90 raw
   bytes (`Type` +0x04..+0x5e) then the type's name String; the tails are 48
   raw bytes (`SpellType`), 27 + eight Strings (`TechType`), 152 + two
   `SimpleArray<u16>` (`ObjectType`; an array is `u32 len`, then if nonzero
   7 more header bytes and `len` u16s), +792 (`UnitType`), +49
   (`BuildType`), +68 (`GoodType`). A walk of exactly 806 records spans the
   sample's stretch precisely — but the stream carries **no class
   discriminator** (dispatch is positional through `types.list`), several
   tails admit the same continuation, and a dynamic program shows the parse
   is ambiguous without the loader's construction order. So the section is
   readable in principle but only against the type-table loader, and the
   reader still ends it by landmark.
3. `Constants` +0x00..+0xd40 raw (the whole loaded `Tuning` block, ending at
   `curr_element`), then +0x804..+0x808 again (`mongol_three_mil_cavalry` —
   4 redundant bytes).
4. `Balance::walk_rules_data`: **493 × 493 u16 walks — the composed combat
   table**, 486,098 bytes, the same table `rondata --types` checks from a
   `DUMP_ALL` dump. This is most of the file, and it makes any recording a
   combat-table ground-truth source that does not need the hang-prone
   `DUMP_ALL` run.
5. 24 tribes (`Tribe` stride 0x5f0): each 1 marker byte + raw +0x54..+0x6c
   (0x18 bytes) + raw +0x70..+0x5f0 (0x580 bytes) = **0x599 bytes each,
   fixed** — a 24-car train with the same marker byte every 0x599 bytes,
   which is the landmark the reader uses to end the rules section without
   deriving step 2. A stride-repeat alone false-positives on the zero runs
   inside Types, so the reader requires a **nonzero** marker and takes the
   **earliest** candidate from which the package stream parses clean to
   exact end of file — in the sample that is offset 0xf1e51, marker `0x8f`,
   and §6's table equality proves it is the true one.

Gating: rules are written only when `save_name` is empty, and read only when
`save_name` is empty **or** the recording's patch version is < 4 — a
scenario recording on a modern patch carries no rules section.

### 4.3 The package stream

To end of file, exactly as ORACLE.md Part 1 had it, one record per command
package:

| bytes | field |
| --- | --- |
| 4 | `frame` — **`Game.frame` at write time**, not a `CommandPackage` field |
| 4 | `play` (issuing player slot, `CommandPackage` +0x04) |
| 4 | `valid` — 1 on the sample's first record, 0 on the other 21,883 |
| 4 | `stamp` (`CommandPackage` +0x00 — wire order is not struct order) — contiguous 1..N in the sample, one per record |
| 2 | `size` (≤ 512, the buffer's size; 10 bytes for 83% of the sample's records) |
| size | `data` — the command payload |

`CommandPackage.group` (+0x0c) and the embedded `Random` are never
serialized, as the first reading had it.

`read_package`'s contract: called with the current frame, it reads the next
record's `frame` and, if it is in the future, seeks back 4 bytes and returns
0 — packages are consumed when their frame arrives. EOF flips the playback
semaphore. There is no count field; the stream runs to end of file
(ORACLE.md's "where read_package stops" is hereby confirmed: EOF).

~~The `data` payload's encoding is the **command format**, `CommandManager`'s
territory, and is deliberately out of this document's scope — it is the next
reading.~~ Read the same day: `docs/COMMANDS.md`, decoded by
`crate::commands` — every payload in the sample parses, 25,779 commands.

## 5. What is not established

- **A recording's header from the install alone** (4780a, item 4780's
  journal): the client's `--record` borrows a finished donor `.rcx` from
  the logs directory for the version and options, so a recording does not
  start from the install alone where the game itself does.

- ~~**The Types section's class sequence** (§4.2 step 2): the per-class
  grammar is now derived (second reading), but which of the 806 indices is
  which class is the loader's knowledge, not the file's — provably, the
  bytes alone are ambiguous. Until the `types.list` construction order is
  read, the reader locates the tribes train by the landmark of §4.2 step 5.~~
  Read: each class fills a fixed index range of `Types::init`, and the walk
  by index is exact on every recording (§16.2, item 4807).
- **`GameInfo.version`'s packing.** The sample holds `0x06740124`, which
  does not decode under the `Version` struct's milestone/month/day/build
  bytes (day 116). `get_patch_version` compares it lexicographically and the
  sample takes the `> 3` arm (its random-info section exists), so the gate
  works; what the bytes mean is open. The banner *string* is written and
  never parsed back — playback checks no version at all, which is why old
  recordings are silently misread rather than refused.
- ~~**The marker-byte hash** — which of the two hash fields supplies it.~~
  The second reading settled it: `hash_value_insensitive`'s low byte, the
  field named at both the write and the compare. The section names still
  live in the runtime string table, so the observed values remain the
  practical anchor: Game `0x16`, GameInfo `0x42`, player `0x50`, rules
  `0x92`, tribe `0x8f`.
- ~~**The +0x36..+0x38 gap**: the decompiler lost one call's arguments
  (§3.1's last row), so the 1-byte row could be 3 bytes.~~ **Settled by the
  sample**: with 1 byte the eight player records align exactly (one marker
  byte, eight times, `0x50`); with 3 they cannot.
- ~~**The command payload encoding** (`CommandPackage.data`) — the next
  mechanic, not this one. Until it is read, the packages give frame, issuer,
  stamp and an opaque payload.~~ **Done, 2026-08-24**: `docs/COMMANDS.md`,
  the full 0x00–0x51 dispatch table with every payload in the sample
  decoding to exact size.
- **2017↔2024 drift, narrowly**: §6's table equality pins the balance and
  tribes spans for the sample, so the one span still resting on a 2024-only
  size is the **start** of the `Constants` block (0xd40) — if the 2017 block
  was a different size, the constants/types boundary is off for old files
  and nothing else moves. A recording made by *this* install has no such
  gap.
- Whether `write_ctw_header`/`read_ctw_header` (Conquer the World wraps the
  container) change anything — out of v1's scope with the rest of CtW.
- **Two issues in one turn** (item 4285, parked 4285b): the 2017 sample
  carries nine packages holding two or three `group`-and-order pairs, 38
  orders (`docs/CLIENT_INPUT.md` §30.2). `minted_packages` writes one order
  a package on strictly increasing frames, so a person who issues twice
  inside one turn is not written as the original writes them.

## 6. What the sample established

`rondata <install> --recgame <file>` parses the whole stream and then checks
the embedded combat table against the one the loader composes from the
install's own XML (`docs/COMBAT.md` §15.2–15.3). On the heavengames sample:

- **All 243,049 cells of the 493 × 493 are equal**, across the seven-year
  build gap (a 2017-build recording against the 2024-build install's data) —
  EE's composed combat table did not change between those patches, and the
  parse is byte-exact or the comparison could not survive.
- The check is pinned as an install-gated test
  (`the_embedded_combat_table_is_the_composed_one`) and it has failed on
  purpose once: one flipped byte in the balance span is caught and named.
- So a recording is now a **combat-table ground-truth source that does not
  need `DUMP_ALL`** — the switch that hangs the game (`docs/ORACLE.md`) —
  and any future recording, including ones this install makes, re-runs the
  same check for free.
- The order stream is real: 21,884 packages over frames 0..21044 (~23
  minutes at 15 fps), **every one issued by play 0** — in a 1-human-vs-4-AI
  lockstep game only real input travels; the AIs are recomputed on playback.
  Stamps run 1..21,884 contiguously; `valid` is 1 on the first record only;
  20,285 frames carry exactly one package.
- **The blind second reading confirmed the whole structure independently**
  (`docs/audit/2026-08-24-recgame.md`): its byte map of the 943-byte header
  is identical, and its backward dynamic program over the full 1.68 MB
  proved the package stream can start at exactly one offset — the same byte
  the landmark finds.

## 7. Playback-oracle preflight (2026-10-15)

The click-free runner accepts `--recording <absolute.rcx>` instead of lobby
options. It retains the source path/hash and reads only §3.1's seed/map prefix
for identity checking; this is **not** a second full container parser. A fresh
capture directory links the source as `input.rcx`, avoiding the original
command-line tokenizer's treatment of spaces and hyphens in filenames.

`RON_REPLAY` selects the native menu's playback result (13), after calling the
native String assignment for `record_game.file_name` from `sys.playback_file`.
Evidence: `SetupWin::exec@005c67f0` instructions at `005c6970..005c697f`,
`TopMenu::check_result@0059b1e0` at `0059b5c0`, and
`Main::run_game_loop@00595f40`'s playback arm. The instrument checks the
assignment and result bytes before patching. It neither loads simulation
state itself nor routes through solo setup. These readings retain blind-review
debt; run900's opening is executable evidence that this build plays the file.

**Measured opening:** run900, Seifer008's 2017 EE match, frames 0..36,
clean exit, map 7, five players, and all five backed-up settings restored.
The recording's seed **340513920** survives `rise.ini` seed **12345**.
`GAME INFO`/`GAMEINFO`, `FRAME` and closing records use the solo log's shape.
`GameLog::init@00933190` names the output **`gamelog_p.txt`**, not
`gamelog.txt`; the runner's stall detector and verifier use it. A playback receipt requires install → menu 13 → contiguous
frames → menu 21, with no solo-modal events, faults or dropped records.

**Absent evidence matters:** the existing Rust parser accounts for all
21,884 packages and 25,779 commands, but finds **zero** `CheckRandom`,
`CheckSums`, or `NextCheckSum` commands in this recording. Its sample test
pins that absence. The emitted checksum log is a new playback measurement,
not an embedded reference. No frame of agreement against recording checksums
can be reported for this file. The combat table still matches all 243,049
cells of this install; that does not certify dynamic playback fidelity.

**Scope correction:** a standard random-map recording does not embed a full
initial entity/world snapshot (§4). It carries setup and loaded rules; the
native game regenerates the world. Only the embedded-save arm carries a save.
A replay harness must explicitly choose reconstruction or a separately captured
starting-state oracle. No snapshot loader or sim parting floor is established
by this preflight. Full playback and its end condition are recorded separately
in run900's ledger/journal; the opening alone proves no end-to-end result.

**Seed control and logging coverage:** a second 37-frame run on the committed
instrument requests ini seed 54321 and still observes 340513920. All 37 RNG
states agree with the ini-12345 opening, as does the complete frame-1 value
block (terminal blocks excluded, no field exclusions). A wider 284-frame
attempt is retained for overlap: the leader-only long recipe agrees in all
1,981 complete printed leader records over frames 1..283, including the two
flag lines preceding each `LEADERDATA`; all 285 shared RNG frames agree.
These are native/native reproducibility checks. The long recipe records
leaders per frame, wider objects only at endgame. `end:MISC` alone emitted no frame
blocks and is not a sufficient playback-oracle recipe.

**Completed range:** run900's successful long recipe records trace frames
0..21044 and closes at dump frame 21045, with exit 0 and five settings restored.
There are 21,044 consecutive complete leader dump blocks (147,308 records).
All 21,045 RNG states match the earlier long trace, whose lifecycle failed.
Quit is explicitly scheduled at the final recorded frame; natural EOF shutdown
is not established. The 2017 recording's original-match fidelity and the
self-contained sim score remain unmeasured.

**The walk, minted (item 4336, 2026-11-17).** run900's captures are gone;
run1650 retakes the opening with the start dump and run1651 plays the file
whole with every frame's draws (`docs/RUNS.md`). Two rows, in
`rondata::diff::sample`:

- **The start built from the header.** The header read as a `GAMEINFO`
  block (`sample::header_lobby`) equals run1650's printed one on every
  keyed field but the version line: the playback prints the running
  build's `00.2024.06.2000`, the header its own `00.2017.08.2100`;
  `(int) version` is 108265764 on both. Handed to the start builder, it
  builds the playback's start block whole, **18,315 of 18,315**. It was
  minted at 17,163: this is the first team game on disk (`TEAM_STYLE` 12,
  the person alone on team 0, the four computers on team 1), and
  `build_game` builds a seat's teammates at once after it
  (`docs/START.md` §2 step 5).
- **The walk's word: 98 of 21,044.** The built start under the turn
  pump on the recording's own packages. A package acts as
  `GameInfo.player[play].who` (`process_group@0094a0c0`). The person is
  `play` 0 at `who` 3, and the stream used to take `play` for the
  leader, so every order went to who 0's units. On frame 98 both sides'
  first draw is `Animal::do_idle+0x83`. Theirs then draws at `+0x1a4`,
  `+0x1d4` and `+0x212`, and ours goes on to `Guy::set_anim+0x97a <
  Guy::inc_time+0x271`, which is their fourth draw: one animal's idle
  arm takes three draws ours does not.

**The word moved: 98 → 444 (item 4347, 2026-11-17).** run1654 retakes the
opening to frame 100 with every unit and figure printed over 84..101
(`docs/RUNS.md`). The animal on 98 is herd 0's peacock (`TypeIndex` 413,
`HERDPEACOCK`): theirs' `8/1`, ours' `8/0`. Positions and the herd's
`(19, 9, 19, 8)` agree on both sides. The pieces do not: run1654's `8/0`..`8/3`
wear 60078, 60079, 60080, 60078, ours wore 60079, 60080, 60078, 60079,
so the 99-frame idle ran out on a different bird. Ours' `8/0` stands
413 from the herd centre and takes the far arm, which draws nothing.
Theirs' `8/1` stands near and draws three times.
`GraphicPieces::get_unit_gpiece@0090c030:37` adds `o` to
`GameInfo.seed`, the lobby's (340513920 here), and this crate added it
to `world->seed` (48607). On every lobby at seed 12345 the two are 12345
and 7236, the same mod 3, so no walk parted on it before. The fix is
`sim::Sim::info_seed`, `sim::ai::Lobby::seed` from `GAMEINFO`'s
`(int)seed` (falling back to the world seed where none is printed).
The test is `a_gaia_figure_s_variant_is_the_lobby_seed_s_not_the_world_s`.
The person has ordered by then: `process_group` on 8, 9, 21 and 28
(run1650). run1654's window walks with the start: 84..91 agree whole.
**On 92 the person's scout `3/0` holds an `EXPLORE_TO` in theirs and a
`MOVE_TO` here**, the next parting by state, ahead of the draws' 444.

**Not established:** `Leader::diplomacy`'s war plan still reads the world seed
(`docs/LEADERS.md` §8.2, item 4341's).

**The word moved: 444 → 2888 (item 4351, 2026-11-17).** The package on
recording frame 91 is `group [0]` then `move_to (39037, 17733)` with
`orders` 1 (`MOVE_TO`) and `queued` 1 (`QUEUE_LAST`), the person's
shift-click. `Group::action_move_near@00704990` hands a scout (`role &
0x10` without `unit_masks & 0x40000`) to `add_move_facing_order` whatever
the group's size. There, a `QUEUE_LAST` `MOVE_TO` of a `role & 0x10` type
sets `unit_masks |= 0x4000000` and becomes an `EXPLORE_TO`
(`005e55c0:24`). This crate's closure answered no, so the scout walked a
plain `MOVE_TO`. The value diff on 92, run1654 `UNITS` for `3/0`
(`TypeIndex` 69, `SCOUT`): order index theirs 3, ours 1 before, 3 after,
toward (39048, 17736) on both. The person's next nine shift-clicks
(recording frames 98 to 112) are explores too. The bit is carried as
`sim::Unit::explore_queued` with its one setter, the clear every
`Unit::clear_orders` makes (in `Sim::close_orders`), and both readers:
`Unit::work@0060d180:122`, which turns a `MOVE_TO` at the head into an
`EXPLORE_TO` at `QUEUE_FIRST`, and the human block of
`Unit::think@005f6e40:231`, which clears it on an idle special unit with
no group. run1654's window agrees whole, 18 of 18 records (9 parted
before). The draws part at frame 2888, draw 32.

**Not established:** whether `work`'s arm or the
think's clear is reached on this file (the move is the conversion's,
scored by mutation in `docs/journal/2026-11-17-item-4351.md`).

**The hook's take and the word 2888 → 3019 (item 4359, 2026-11-18).**
run1662 plays the sample whole under the `RON_CHECKSUMS` hook (22,077
sets, `docs/RUNS.md`), and `diff::sample`'s
`the_sample_s_lines_against_the_hook` holds our walk's twelve lines
against it on every frame. Theirs' walls stay empty all game; the first
shot in flight is on 2929 and the first death object on 3365, so the
sample is the first walk on disk where ammo and deaths are not empty.
Our walk holds its first shot on 2929 too. By state, builds, leaders and
world part on frame 0 and goods on 1, though the start block agrees
record for record; units part on 92, a frame whose `UNITS` records agree
whole; then groups 927, guys 2920, cities 3176, items 3976
(`SAMPLE_LINES`). The draws' word moved twice. On 2887 the person's units
(sent on 2747) strike computer 4's capital `4/2000`, and
`take_damage`'s city-building arm rings the city's bell
(`Sim::city_struck_alarm`, `docs/AI.md` §416.2): 2888 → 2908. Without the
arm, run1662's cities line parts on 2888 (ours 3376104779, theirs
164251019). On 2901 computer 4's `ai economic` asks `was_city_raided`,
which this crate read as never, though the capital's light blow had
stamped `raid_stamp` 2887; it reads `CityData +0x18` now
(`was_city_raided@009fd3e0`): 2908 → 3019.

**The word 3019 read on run1674's window (item 4380, 2026-11-18).**
run1674 prints every unit and figure over 3013..3021 (`docs/RUNS.md`).
The 4359 hypothesis does not stand: every army of every computer is
empty in our walk over 3014..3019, and the units that part are not
soldiers. **One unit parts on every block, the person's SCOUT `3/0`**
(`TypeIndex` 69, land), on the tenth `EXPLORE_TO` of its queue, to
(42216, 31320). On 3013 ours stands at (39311, 32904) with the move's
`dest_x` 39912, and theirs at (39801, 32538) with 40680. The two paths agree
on their first 61 nodes. Ours holds three more, (41448, 32088), (40680, 32856) and
(39912, 32856). They are the rest of a grid detour our walk pushed on 2892
round computer 1's capital (the Woodcutter `1/2001` at (40128, 31680),
the Market `1/2010`, the Library `1/2005`), after both sides refused
the straight line on 2891 (`Unit::do_move+0xe84 < Unit::do_explore_to`,
one draw each). Theirs' scout at 3013 walks straight from the south to
(40680, 31320) through the ground ours went round. On 3019 theirs' scout passes
computer 1's MERCHANT `1/17` (`TypeIndex` 61), close enough for theirs'
draws 1 to 5 (two `move_step+0x823` pairs and a `turn_towards`) to be the
two units' steps; that is not checked unit by unit. On 3020 `1/17` takes a collision at (39826,
32220) in theirs and none in ours. **Not established:** whether theirs'
capital stands on the cells ours does on 2891, which needs a `BUILDS`
print there, and the grid route theirs took.

**The lines by range at the start (item 4384, 2026-11-18).** run1678
replays the sample to 100 with the range record and all twelve lines kept
(`RNG_MASK` 0xfff, `docs/RUNS.md`). Its 111 sets are run1662's. In
`diff::sample`, `the_sample_s_ranges_name_each_first_parting` holds each
line range by range (`SAMPLE_RANGES`). A leaders range starts at
`LeaderData +0x8`.

| line | frame | first parting: range record field: ours, theirs |
|---|---|---|
| units | 92 | 439 0 `unit_masks`: 8, 0x4000008 |
| builds | 0 | 10 2000 `ever_seen_completed`: 23, 3 |
| leaders | 0 | 1 0 `chat_status[3]`: 0, 1 |
| goods | 1 | 145 29 `ever_seen`: 0x04, 0x17 |
| world | 0 | 3626 `seen2` +0x2340: 0x04, 0x17 |

State 0 parts on 28 ranges, and all but nine are the team game's. Builds'
21 rows are `ever_seen_completed`. `Wall::activate` copies the owner's
`ally_mask` (`+0x6929`) into it, and theirs' mask for leaders 0, 1 and 2
reads 3, 2 and 7 on state 0, against ours' whole team, 0x17. Each
computer's `chat_status` toward the person is 1, and so is the person's
toward each computer. `Game::init_teams@0058ae70`'s tail writes 0 there
only for a teammate once any seated leader has one (`semaphore[0] & 0x80`).
Ours writes 0 on every seated slot, which is the free-for-all arm. The
person's `diplos`, `treaties` and `aggression` part on the unseated slots
5 to 7, where theirs holds a teammate's values. The nine rows left are
leader 2's `oil_patches` order, two buildings' `z` and six `seen2` cells.
Units' 92 is the explore bit, which item 4351 carried as
`sim::Unit::explore_queued`, outside the word `checksum/units.rs` builds.

**Item 4388: 24 of the 28 taken** (`SAMPLE_RANGES`). *Diff-backed* on
run1678's state 0, each by a mutation:

- **The mask.** `Setup::build_game@005ac190` calls `Leader::init` over
  `start_list`, the start permutation, and `Leader::init`'s loop ors a slot
  into `+0x6929` when `LeaderData::is_ally@006edb50` holds, which reads
  **both** leaders' `diplos`. A teammate not yet initialised is left out:
  the permutation 1, 0, 2, 3, 4 gives 2, 3, 7 and 0x17.
  `Wall::activate@0063e4b0` ors the stored byte. Builds 21 → 2 parted.
- **`chat_status`**, `Game::init_teams`' 0x80 arm: with a seated
  teammate anywhere, only a teammate pair reads 0.
  `Game::is_cooperative@00594810` is team style 8 to 10 (11 and 12 with
  two records on one `who`, not carried).
- **An unseated slot is the lobby's record 0.**
  `LeaderData::get_player@006ec0f0` returns 0 when no active record
  carries the leader's `who`. The sample's record 0 is the person (team 0),
  so the person's `Leader::init` writes slots 5 to 7 a teammate's row.
  Leaders 6 → 1 parted.

Four ranges were left; item 4394 took the `seen2` cells (not a unit's
reveal, as guessed) and goods' `ever_seen`.

**Items 4394 and 4397** (their journals), *diff-backed* on run1678, each
by a mutation: frame 0's `update_all_seen` (`Game::run@00584590:722`)
shares each team's `seen2`; `plan_strategy:314` marks `new_rares` goods
`ever_seen`; `Setup::reinit_game_units@005abf90` (`Game::init:629`)
samples every `z` again; `build_cities@005ab910` leaves the oil to
`compute_all_territory`. By sum: goods 1 → 4094, world 0 → 1716, builds
0 → 76, leaders 0 → 241. State 0 is whole by range.

**Item 4405: the window whole by range.** *Diff-backed* on run1678, each
by a mutation:

- **Builds on 76**: the person's `city_gather` (kind 0x1a1) lays five
  Farm points on `3/2000`, appended (`622efe`) in `city_down` order.
  `PtrLinkListAbstract<GatherPoint>::walk_data@004708a0` walks from
  `head_node->prev` by `prev`, last point first: `758 2000 gather[k]`
  32640|31872 and three more agree. Builds by sum 76 → 525.
- **Units on 92**: `unit_masks & 0x4000000` (`Unit::explore_queued`)
  is on the word: `439 0` 8|0x4000008 agrees. Units 92 → 532.

All twelve agree to 100.

**Items 4412, 4414: run1697, to 560**. *Diff-backed*, each by a
mutation:

- **Leaders on 241**: leader 4's `strong[2]` toward teammate 2, 32|0.
  `Leader::diplomacy`'s `6bd02a` (`leader_flags & 4`) skips the building
  lines and the war count for a computer target. → 2112.
- **Builds on 525**: the Lookout `3/2008`'s `flags` 1|0x41;
  `Object::init@00647750:39` ors `0x40` for a `DETECT` type. → 3029.
- **Units on 532**: the Citizen `3/6`'s `THINK` walks
  `UnitOrder::walk_data@0047f2b0`, the flags byte (`04`), which ours left
  out. → 2112.

run1710 holds every first parting to 3,100 (`SAMPLE_RANGES_1710`):
groups 927 → 2888 (4419, 4422; GROUPS §24.2); world 1716 → 2921, no
exit lights a disc (4424; VISION §6); units 2112 → 2700, leaders → 2989,
allies bleed nothing (4429; ATTRITION); units → 2888, a refused
slot moves (4432; GROUPS §6.6); units → 2892, a `GARRISON` walks
target and `search`, groups → 3053, the bell's group is pushed (4440;
CHECKSUM §17).

## 7.1 The 2017 sample's first parting

**7502 to 8000 (items 4569 to 4642).** Player 3's rare bit 22 caps its
goods at 3440 [(Diamonds)](journal/2026-11-24-item-4569.md); the Scout
`3/0`'s auto-explore bit and the cities' marks emit live on 7538
[(Scout)](journal/2026-11-24-item-4639.md); the Market's rally lookup
reads player 3's visibility on 7611
[(Merchant)](journal/2026-11-24-item-4641.md); Farm `2/2006`'s alert moves
group 2's muster cell to (6,45) on 7935, and run1786 agrees on all eleven
lines through 8000 [(muster)](journal/2026-11-24-item-4642.md).

**8522 to 9505 (items 4643 to 4645).** Forced March holds group 198 at
formation −1 [(4643)](journal/2026-11-24-item-4643.md); hot key 55
expands to seven squad members [(4644)](journal/2026-11-24-item-4644.md);
a regrown figure moves to its own position
[(4645)](journal/2026-11-24-item-4645.md).

**The factory's object rally (item 4646).** Trainee 3/34 takes a move to
(8952,21240) from (10872,20760); 8001–10000 agrees on its eleven lines,
state and draws 9602 → 10207.
[Factory rally comparison](journal/2026-11-24-item-4646.md)

**Leaving a city on the player's phase (item 4647).** Run1827's Senator
2/78 leaves Village 2/2022 on 10206: once per 32 frames, phased by owner,
a computer occupant leaves when the centre's alarm and under-attack flags
are clear; the companions snap to the captain's angle.
[City exit, original predicate controls and tile-list boundary](journal/2026-11-24-item-4647.md)

**The retained gathering list (item 4648).** Building 2/2017's list keeps
320 allocated slots as it shrinks (218, 108, 68 tiles); buildings move to
11487.
[Gathering list comparison](journal/2026-11-24-item-4648.md)

**The Horse Archer's ordered target (item 4649).** Seven units get the same
order on 10652. Only 3/16 can fire on the move. On the next tick it records
owner 0, uid 58 and bit 256. The six peers retain their previous fields.
The second target is unit 0/82, uid 114. All eleven captured lines agree
through 11486. On 11487 Crossbowman 3/98 stops here while the original
continues its move. Draws still agree through 11487.
[Target comparison](journal/2026-11-25-item-4649.md)
Item 4877 removed one condition from the number re-read. It no longer waits
for bit 256. `cavarch_fight` hands the pair to `fight` as a number whether
or not it is marked, and `valid_target` asks whatever holds that number now.
On run1857b's packet, the TI 58 unit `3/91` holds `(44, 2)` unmarked. `2/44`
is now a younger Citizen, and the original asks it.

**The Crossbowman's second search (item 4697).** On 11486 unit 3/98
rejects its first chase position. The mandatory attack still names unit
0/82. Searching around that target's stored position with its unit-type
radius yields (19656,27144). All four path nodes, the movement on 11487,
and all eleven recorded lines through 11500 agree. The next unit
difference is on 11688 and the next unequal draw is on 11728.
[Chase comparison and radius control](journal/2026-11-25-item-4697.md)

**Garrison while packing (item 4698).** Player 3 sends siege units 92 and
110 into building 2047 on 11687. Unit 92 keeps its packing cast and
replaces its subsequent move with garrison. Unit 110 replaces its move
with garrison immediately. Both order lists agree after the package
and on the following ticks. The next unequal state is 12354 on leaders,
when player 2 puts Agriculture in its fourth research slot. Draws agree
through 12356. [Order and peer comparison](journal/2026-11-25-item-4698.md)

**Bison and Granary research (item 4699).** On 12353 Bison prices
Agriculture at 100 timber and 100 metal; its offer, 447360, takes the
fourth slot from Carpentry as in run1844. Units next part on 12520.
[Price, affordability and production-list checks](journal/2026-11-25-item-4699.md)

**Squad garrison (item 4700).** Player 3 orders unit 59 into building 2037
on 12519. On 12520 the original links the building to 59, then 118,
then 119; the followers in squad order bring all 8035 ranges into
agreement. Units part again on 12583. [Garrison links and controls](journal/2026-11-25-item-4700.md)

**A razed site and its builder (item 4701).** A shot from 3/110 destroys
building 0/2035 on tick 12582. Unit 0/1, still ordered to build there,
keeps its 20 remaining health. A surviving building can pass some damage
to its builders. The first mismatch moves to the Scout's order on 12663.
[Event log, earlier controls and held-out effects](journal/2026-11-25-item-4701.md)

**The revealing Scout (item 4702).** On 12662 an auto-exploring Scout
reveals goody 19; group 198 matches. First mismatch 12872, draws 12928.
[Recorded fields and the two controls](journal/2026-11-25-item-4702.md)

**The mixed selection (item 4703).** On 12871 player 3 moves seventeen
figures and three inside building 2037, which gets one group entry.
The earliest differences move to 13610, draws 13608.
[Groups before and after the command](journal/2026-11-25-item-4703.md)

**The city transfer (items 4704–4706).** The city at zero health accepts
the 33-figure group order on 13609. The General then finishes his
Forced March animation while idle. When the city changes hands, its camp
keeps all 142 resource tiles in order. All five transferred buildings
carry the ejection flag until their next processing pass. The first
state difference is now the leader and city trade recount on 13672.
Draws agree to 13910. [Group and city](journal/2026-11-25-item-4704.md)
· [General](journal/2026-11-25-item-4705.md) · [Camp](journal/2026-11-25-item-4706.md)

**The second city transfer and the blocked horse archer (4707–4711).**
Caravans stop counting previous deliveries when they get a new route.
Group 130 carries its live army record through emptying and reuse.
City 0/2022 returns to its founder with all four dependent buildings.
Town 0/2008 then admits its zero-cost patriot. On tick 14549 horse
archer 3/16 runs into animal 8/8. It drops the chase and searches from
its current position. These changes move the first state difference
13672 → 15217 and draws 13910 → 15245. The first item difference
moves 15746 → 16960. At 15217 animal 8/1 takes the first step of a
two-node route to (14568,7416) in the original.
[Trade](journal/2026-11-25-item-4707.md) · [Group](journal/2026-11-25-item-4708.md)
· [City](journal/2026-11-25-item-4709.md) · [Garrison](journal/2026-11-25-item-4710.md)
· [Collision](journal/2026-11-25-item-4711.md)

Animal 8/1 prices player 3's territory as enemy land. It follows
the original two-node route on 15217. The first differing state moves
to 15317, draws to 15909, and items agree through all 21044 states.
The new chariot 0/81 has two figures on both sides. Its recorded
allocation has three slots and the simulation has two.
[Animal route](journal/2026-11-25-item-4712.md)

Reusing the merchant's array accounts for the chariot's third slot.
The units line moves 15317 → 15526 and the guys line 15317 → 15831.
Draws hold at 15909. On 15526 the original carries unit 3/108's old
defensive post to its next attack. [Allocation](journal/2026-11-26-item-4713.md)

Unit 3/108 retains its defensive post when hit on 15525. Its replacement
attack names the original target and post and the first unit difference
moves to 15592. Draws hold at 15909. [Retaliation](journal/2026-11-26-item-4714.md)

The new scout keeps its rally order on 15592 and completes training
with its queued-exploration flag clear. Units reach 15666, where
player 2's decoy 110 starts taking damage in the original and its
owner receives the first attrition stamp. [Scout](journal/2026-11-26-item-4715.md)

On 15665 the decoy steps into player 4's detector cell. The original
tests `seen3` against the complement of player 2's **stored** ally
byte (`+0x6929`, 5), not its diplomacy (23); the listing reads the
byte itself (`610cf8`..`610d14`). The first parting moves 15666 →
15950 (ammo; units 15953) and draws 15909 → 15951. Items 21044 →
16948 is a named fall: player 2's scout lights item 16 early in a
game parted since 15954.
[Decoy](journal/2026-11-28-item-4716.md)

The ammo round of 15950: the Asian Carabineer `3/101` (TI 190, piece
1196) launches from its muzzle, (22797, 34325) at z 784, as theirs (item
4801, parked 4656a built). The first parting moves 15950 → 15953; items
16948 → 21044, the fall closes. *Diff-backed* by the lines and by
`the_original_s_release_agrees_on_every_cell_for_item_4801`.
[Muzzle](journal/2026-11-28-item-4801.md)

The draws of 15951: the person's twenty captains at the city `0/2008`
(health 0) are in range by the slot alone, `Group::action_attack@00712490`
asking `006486b0`'s `flags & 1`, so no ring walk (item 4803). The first
parting moves 15953 → 15968, draws → 15972; deaths 16005 → 15998, a named
fall. *Diff-backed* by the lines, the draws and
`a_group_at_a_building_at_its_ceiling_takes_no_ring_draw`.
[Slot](journal/2026-11-28-item-4803.md)

World range 3624 is the tile mask: on 15968's capture of `0/2008`,
`Cities::capture_city@00733380:1117`–`:1131` remasks every swapped
building (`Wall::mask_me(n, 1, REGEN_SIMPLE)`), taking the road off Farm
`3/2066`'s footprint (item 4808): `mask` 0x2113|0x2103 agrees. The first
parting moves 15968 → 16177 (leaders), draws 15972 → 16263; deaths 15998 →
16269 closes the fall. *Diff-backed* by the lines, the draws and
`a_capture_remasks_the_swapped_farm_and_takes_the_road_off_its_footprint`.
[Remask](journal/2026-11-28-item-4808.md)

Leader 0's Forced March bit (`+0x1` `0x8000`) clears on 16177 in
theirs: its hero `0/74` (TI 355, land) dies on 16176, and
`Unit::close@0060ee50` → `Heroes::close_hero@0073a480`'s
`Caster::process_spells(o, who, 1)` takes its spells and runs
`Leader::verify_spell_flags`. Ours gave the slot back and nothing more.
Leaders 16177 → 16178. Draws hold at 16263. *Diff-backed* by the sample's lines and by
`a_marching_hero_s_close_takes_the_leader_s_march_bit_with_it`.
[Close](journal/2026-11-28-item-4812.md)

On 16177 The Senator `3/27` (TI 353) becomes The Monarch (354), and
`Unit::set_type@00612fa0`'s `NORMAL` tail, past
`xpack_rtm_version`, opens a supply slot by
`Supplies::init_supply@0073ad40` for an `is_supply` type. Ours' adapter
answered no. With the tail carried, leader 3's
`supply_mark` 1|1 and `3/27`'s `supply` 0|0 on 16178: 16178 → 16334
(ammo), draws 16263 → 16625. *Diff-backed* by the sample's lines and draws,
and by `a_set_type_into_a_supply_type_takes_a_supply_slot`.
[Monarch](journal/2026-11-28-item-4818.md)

The Keep `0/2038`'s round of 16334 lands on the Large City `3/2063`'s
near face, as theirs (`Ammo::init@0067bbf0:388`): 16334 → 16626.
[Near face](journal/2026-11-29-item-4822.md)

**who=0's patriot `0/74` (TI 355), dead on 16176, is reborn on 16625**
(item 4827). who=0 holds no Senate, so `Build::process@0061edf0:345`'s
city arm trains it at its first city, (23928, 43320) as theirs: units
record 94 `type` 50|355 → 355|355, `guys.length` 1|3 → 3|3. The first
parting moves 16626 → 17073 (units, groups), draws 16625 → 17263.
*Diff-backed* by the sample's lines and draws, and by
`a_leader_with_no_senate_has_its_hero_reborn_at_its_first_city`.
[Reborn](journal/2026-11-29-item-4827.md)

**The person's shift-move of 17072 takes its angle from a cast's target**
(item 4831): a `CastOrder` is a `TargetOrder` to `UnitData::get_final_loc`
(`docs/ORDERS.md` §17.3), and the Spies `3/135`, `3/153`, `3/156` (TI 58)
each hold one beneath a move. Group 203's `o_angle` 1730871296|806027264 →
806027264|806027264 on 17073: units 17073 → 17342, groups → 17344, draws
17263 → 17342; the first parting is builds 17192. *Diff-backed* by the
lines, the draws and `get_final_loc_reads_a_cast_s_target`.
[Cast](journal/2026-11-29-item-4831.md)

**A gather point on a dead unit names its hot key's new leader** (item
4835): `HotKeyGroups::kill` takes the closing unit out of its owner's slots
(`docs/CLIENT_INPUT.md` §22.5). The Barracks `3/2047` held `(139, 3, 3)`;
`3/139` (TI 230) closed on 17191 in hot key 1's slot, and range 5532
`gather[k]` (13704, 36360, 0)|(107, 3, 3) → (107, 3, 3)|(107, 3, 3) on
17192: builds 17192 → 17359; the first parting is world 17237, draws stand
on 17342. *Diff-backed* by the lines and
`a_gather_point_on_a_unit_that_dies_names_its_hot_key_s_new_leader`.
[Hot key](journal/2026-11-29-item-4835.md)

**A bribed copy lights its disc where it is set down** (item 4838,
`docs/VISION.md` §6): `2/85`'s copy `3/184`, bribed on 17236, at fog
(24, 52). Range 3625 `seen` `04040c0c`|`0c0c0c0c` → `0c0c0c0c` on 17237:
world 17237 → 17344; first parting ammo 17281, draws stand.
[Bribe](journal/2026-11-29-item-4838.md)

**The Mortar fires from its bay** (item 4841): `2/90` (TI 274, piece
224) had no row and left its square. Two keys swept on run1579: range 7
`launch` (14376, 39480)|(14363, 39450) → as theirs on 17281, `sz` 414.
Ammo 17281 → 17343; first parting units 17342, draws stand.
[Mortar](journal/2026-11-29-item-4841.md)

**The member walk is over the live array** (item 4853):
`Group::target_opportunity@007107d0` re-reads `+0x8cc[i]` and `+0xc`
each pass. On 17341 `2/42`'s find prunes the dead `2/103`, `2/87`
slides under the index and is not asked (run1857b). Record 87
`orders.count` 0|0 on 17342: units 17342 → 17679, draws → 17749.
[Member walk](journal/2026-11-29-item-4853.md)

**A human builder's repair keeps its mark** (item 4859):
`think_peasant@005f5760:112`–`:117` asks a human's `find_repair_spot`
ahead of the `0x400` clear (`docs/ORDERS.md` §5.9): `3/178` repairs
`3/2073` on 17679. First parting 17679 → 18138, draws 17749 → 18144.
*Diff-backed*.
[Repair](journal/2026-11-29-item-4859.md)

**A captured camp steps off its own footprint** (item 4881):
`Objects::init_build@0065d190` snaps with the owner, and `Wall::swap_team`
calls it while the old camp stands: the captured Woodcutter `2/2058`
moves to (15360, 43968) on 18784, as theirs. First parting 18784 →
19558, draws 18783 → 19557. *Diff-backed*.
[Captured camp](journal/2026-11-30-item-4881.md)

**A zero-score trainer takes the batch** (item 4888, `docs/AI.md`
§29.5): `produce_unit@006cb9e0`'s military arm starts its best at −1.
On 19557 who=2's second TI 173 queues at the zero-score `120`. First parting 19558 → 19733 (leaders), draws 19557
→ 19960. [Zero-score trainer](journal/2026-11-30-item-4888.md)

**A building's raze plunders** (item 4889, `docs/CITIES.md` §8.3):
`do_damage@0064a480:931`–`:939` asks the attacker's `domain`, never its
kind; leader 0's `0/70` razes the Farm `3/236` on 19732, `bucket[0]` 277
→ 297. Parting 19733 → 19963, draws 19960 → 20362. *Diff-backed*.
[Raze plunder](journal/2026-11-30-item-4889.md)

**An upgraded trainer goes to the tail** (item 4893, `docs/AI.md`
§29.4): `Wall::set_type@00640da0`'s stats pair re-appends an active
trainer to `mil_trainers`; the person's age on 19962 reorders leader 3's
list. Parting 19963 → 20252. *Diff-backed*.
[Trainer tail](journal/2026-11-30-item-4893.md)

**An Oil Well snaps to its oil** (item 4896, `docs/CITIES.md` §2.2):
`snap_center@00636190`'s oil arm stands the person's Oil Well of 20251 on
good 13's cell (23424, 24192), where ours refused it `NoOil`. Parting
20252 → 20268, draws whole to 21044. *Diff-backed*.
[Oil snap](journal/2026-11-30-item-4896.md)

**The sample is whole** (item 4899): no ranges record reaches 20268, so
`tools/adler_solve.py` solved the hook's sums. A kept figure's
`Guy::init_real@005db6b0(g, 1)` zeroes the turrets and `reset_pivots(1)`
rests them: the Carabineer `3/131` → Armored Car on 20267,
`turret_angles[0]` `0xf7150000|0`. `action_move_near@00704990:897` turns
`curr` by the leader's waypoint: group 199 (`3/136`) on 20907, `3/150`'s
`curr_y` low byte 187|188. Units, guys, groups → 21044. *Diff-backed* by
sum. [Whole](journal/2026-11-30-item-4899.md)

## 8. The writer, our own file, and the original playing it (item 4058, 2026-11-10)

### 8.1 The round trip: every recording on disk, byte for byte

`recgame::write` is `parse`'s inverse, written from §2–§4 rather than from
`write_header`/`write_package`. `every_recording_on_disk_round_trips_byte_for_byte`
decompresses, parses, re-encodes every payload through `commands::encode`
(the decoder's inverse), writes, and compares the decompressed streams:
**50 of 50** (`RECORDINGS_ROUND_TRIPPED` of `RECORDINGS_ON_DISK`), 288,407
packages and 325,904 commands. The denominator is the bottle's `Logs\` (49,
this install's, 2026-08-20 to 2026-09-27, `00.2024.06.2000`) and the 2017
sample. The profile's own `Recorded Games` under `~/Documents` is not in it:
that directory is consent-gated, and run1036's ledger counted 942 files
there (parked 4058a).

**Which bytes are re-encoded and which are carried.** A span copied without
being parsed proves nothing about itself, so per section:

| section | re-encoded from parsed fields | carried as bytes |
| --- | --- | --- |
| §3.1 | the three markers, the version string, `GameInfo.version`, seed, the three checksum knobs, `flags`, the 30 option bytes | — |
| §3.2 | every slot's marker and `flags`; an active slot's 0x39-byte record field by field (`synced_*` ×10, `caravan_frame`, `pop_cap_frame`, `flags` again, `tribe`, `who`, `team`, `handicap`, `play`, `pauses`, `diff`) and its name | — |
| §3.3 | both u64 ids and the four strings | — |
| §3.4 | `frame`, the semaphore's `bits` and `size` (the mask's length), `graphic_tick`, `save_name` | `Game` +0x554..+0x6e4 (0x190 bytes); the 32 mask bytes |
| §4.1 | each `(team, nation)` pair and the closing `World` +0x30 word | — |
| §4.2 | the rules marker; the 4-byte re-walk, **derived** from the block's +0x804..+0x808; all 243,049 combat cells; the tribe marker | the Types stretch (500,334 bytes in all 50); `Constants` +0x00..+0xd40; the 24 tribes' 0x598-byte bodies |
| §4.3 | every package head, and every payload decoded and re-encoded | — |
| a cut tail | — | the partial record (below) |

Because the re-walk is derived, all 50 recordings confirm §4.2 step 3's
claim that the four bytes after the block are +0x804's.

**What the round trip found.**

- **Two recordings end mid-record**: `Playback - 2026.08.20 01'34'39 (Thu)`
  stops inside package 835's payload at byte 0x1002ed (frame 834, size 10,
  three bytes present; a 21-byte tail), and `Playback - 2026.08.24 17'20'55
  (Mon)` one byte into package 3,903's head at byte 0x115ff8. Both are
  uncompressed: games killed before `finalize` (0x952b40), as §1 predicted.
  Neither parsed before this item, because the tribe-train landmark wants
  the packages to reach end of file exactly. The reader now accepts a cut
  partial record, but **only when no candidate parses clean**, and keeps it
  in `RecGame::truncated` (`a_recording_cut_before_finalize_keeps_its_partial_record`).
- **`rename_city` carries stack bytes past its terminator.** Its 22-wchar
  name is copied whole, so whatever followed the NUL rides the wire:
  `17'27'47`'s frame 8516 "Norwich" and `20'17'33`'s frame 14401 "Napata"
  carry them. The decoder dropped them. `Command::RenameCity` now keeps them
  as `after_nul` (never read; a command built here pads with zeros).
- **Constant across all 50**: `Game`'s run-state stretch, the semaphore
  (`bits` 256, mask `08 00 …`), start frame 0, and the blob's closing word
  equal to `MAP_STYLE`. `graphic_tick` is not constant (15,805 to 29,911,208).
  The rules section takes **two values**: the three recordings with
  `STARTING_TECHNOLOGY` 3 part from the other 47 in 274 single bytes, all
  inside Types, each a type's value 2 lower (the age offsets). The 47 include
  the 2017 sample, on another map, another difficulty and another build.
  `what_our_file_borrows_is_constant_for_one_lobby_s_options` asserts this.

**Seen red**, each a one-line perturbation, run and reverted: an active
slot's `pauses` written +1 (0 of 50; the sample parts at byte 0xaa); the
re-walk taken from +0x800 (0 of 50, byte 0x7b37b); a camera's `zoom`
encoded +1 (0 of 50, byte 0xfa4ef); each combat cell byte-swapped (0 of
50); `after_nul` dropped (48 of 50, `17'27'47` parts at 0x13710f). The
constancy test with the rules split by difficulty instead of option 16
fails.

### 8.2 Our own file: the harness lobby

`recgame::from_lobby` builds a recording from the `GAMEINFO` block's fields
and `PLAYER` rows, the same input `diff::from_lobby` builds the start from
(`docs/START.md` §7), and a package list. Our file is run53's lobby (Great
Lakes, seed 12345, tribes 4 and 11) with `no_input_packages`, closing on
frame 24,000: `~/ron-golden/recordings/item4058-ours-greatlakes-24000.rcx`,
written by `the_lobby_s_recording_is_written_and_reads_back` under
`RON_RCX_OUT`.

| section | computed from the lobby | borrowed from a donor | chosen |
| --- | --- | --- | --- |
| §3.1 | version string, `GameInfo.version`, seed, checksum knobs, `flags`, the 30 options | the Game and GameInfo markers | — |
| §3.2 | each slot's `flags` (both copies), `synced_*`, `pop_cap_frame`, `tribe`, `who`, `team`, `handicap`, `play`, `pauses`, `diff`; inactive slots' `flags` 0 | the player marker | `caravan_frame` 0 (not printed); names `Player <play + 1>` (the block prints the leader's name) |
| §3.3 | ids 0, strings empty (`MODS 0`) | — | — |
| §3.4 | `frame` 0, `save_name` empty | the 0x190-byte run-state stretch; the semaphore | `graphic_tick` 0 |
| §4.1 | `(team, tribe)` per active slot, `MAP_STYLE` | — | — |
| §4.2 | — | **the whole rules section**: Types, Constants, the combat table, the tribes | — |
| §4.3 | stamps, frames, the closing package | the frame-0 `leader_options` payload (the profile's auto-manage settings; the same 33 bytes on all 49 of this install's recordings) | — |

The donor is the first finished recording on disk with our version string
and our 30 option bytes, but for `TEAM_STYLE`; `from_lobby` refuses any
other (`donor_serves`), because §8.1 shows the rules move with the options.
**`TEAM_STYLE` alone does not move them** (items 4382, 4387): the three
pairs in the profile's `Recorded Games/` that differ in that byte alone
(East Indies, styles 0 and 1, difficulties 5, 5 and 0) carry equal rules,
run state, semaphore and markers (`mint_4387_the_demand_s_game`'s `MINT
pair` rows), and no Great Lakes game at style 0 has been recorded, so a
style-1 donor serves a style-0 lobby. **`PLAYERS` does not move them
either** (item 4527): the 23 finished donors that seat three on a lobby
another donor seats two on (17 Great Lakes, 6 East Indies) carry equal
rules, run state, semaphore and markers, and no donor of the profile's
1,654 seats three on any of the fifth battery's lobbies (§12.3), so a
donor may differ in `PLAYERS` too
(`the_borrowed_sections_move_with_neither_team_style_nor_players`, over
`RON_RECGAME_DIR`; seen red with one side's run state bent). No donor
seats four or more, so the widening is measured from two seats to three
alone. It is read from the user's install at run time and never kept.

**Against the original's own recording of this lobby's game**
(`Playback - 2026.08.25 00'39'07 (Tue)`, 24,001 packages over frames
0..24000), our header parts on **two fields** and no others: the AI slot's
`tribe`, 11 here against 24 there (the lobby's "random", rolled after the
header is written; ours takes the block's resolved nation), and
`graphic_tick`, 0 against 2,801,115. Markers, version, seed, knobs, flags,
all 30 options, all eight slots, the tail, the run state, the semaphore, the
blob and the rules are equal. The packages differ by design: theirs is a
`camera` every frame, `player_speed` telemetry and frame 0's
`leader_options`; ours is the `leader_options` and one empty package. Seen
red: names written `Player <play + 2>` adds both slots to the list.

### 8.3 The original playing it

The click-free lane opens our file and plays it (`docs/RUNS.md`, run1560a,
run1560b and run1560): 301, 2,401 and 24,001 frames, exit 0, seed 12345,
map 14, the two players. The original's playback agrees with run53's live
game on every frame's RNG word (`rngcmp.py`: 301, 2,401 and 24,001 in
common, 0 differing).

`the_original_s_playback_of_our_file_walks_in_lockstep` walks the built
start (`docs/START.md` §7.4) against each take, the playback's trace for
draws and its dump for records (`PLAYBACK_WALKED`):

- run1560a, `end:MISC,UNITS=3`: draws agree on **300 of 300** frames,
  count and sequence; **299 records compared whole, none parted**.
- run1560b, `end:MISC`: draws agree on **2,400 of 2,400** frames; one record,
  none parted.
- run1560, `end:MISC`, the game's whole length: draws agree on **24,000 of
  24,000** frames; one record, none parted.

**The value diff: nothing parted.** No frame, no record, no field. Seen red:
the lobby's seed given to the built start as 12346 parts the draws at frame
0 and all 299 records (first: frame 1, `unlinked_units` 12).

The playback's pace at the trace-only recipe is **11.7 frames a second**
(run1560b's runner); the full-length take, run1560, ran 28.7 minutes.

### 8.4 Confidence, and what is not established

- **Diff-backed**: the wire layout of every field §8.1 re-encodes (50
  recordings byte for byte, five perturbations red); the re-walk's
  derivation; the constancy of what our file borrows; the original opening
  our file and playing it in agreement with its own live game (24,001 frames
  of RNG words) and with this crate's built walk (24,000 frames of draws, 300
  records).
- **Read once, from the decompile**: that a size-0 package is legal
  (`read_package`'s `size != 0` guard, 0x952d90) and that end of file one
  frame after the last package ends playback (the `feof` arm). Our closing
  package sits on frame 24,000: run1560 read it in step and quit by command
  on that frame, so the size-0 package is now seen and the end of file one
  frame on is not.
- **Not established**: whether a slot written with tribe 24, as the original
  writes it, replays the same (both takes used 11); what reads
  `graphic_tick`; whether a playback without `camera` and `player_speed`
  differs in anything beyond units over 300 frames and draws over 24,000. The Types stretch is still not derived, so our file
  needs a donor with the same options but for `TEAM_STYLE` and `PLAYERS`:
  one exists only for a lobby this install has recorded. Multiplayer, CtW and scenario recordings are out of
  scope.

## 9. Minted orders: one list of packages, both sides (item 4059, 2026-11-10)

§8's file holds no orders. This step puts three in it — a unit moved, a
unit trained, a building placed — issued by a script, and holds our walk
against the original's playback of it frame for frame. One list of
packages is the single source of both: encoded into the file the original
plays, and applied to our walk through the order door.

### 9.1 The script and the packages

`diff::minted::script()` is a list of `(frame, play, commands)` in the
wire's typed vocabulary (`crate::commands`, `docs/COMMANDS.md` §1–§4).
`recgame::minted_packages` turns it into packages as a single-player
recording stores them (`docs/COMMANDS.md` §2): frame 0's `leader_options`
(§8.2's, borrowed), then each order its own package on its own frame,
then §8's closing empty package on 24,000. Stamps run 1..5, `valid` is 1
on the first record only, the payloads plain. `no_input_packages` is now
`minted_packages` with no orders, so §8's file is unchanged (its test
still pins it against the twin). The file is
`~/ron-golden/recordings/item4059-minted-greatlakes-24000.rcx`, 59,280
bytes, SHA-256 `9de7f0ae…387c4d`, written by
`the_minted_packages_round_trip_and_name_the_built_start_s_objects`
under `RON_RCX_OUT`.

All three are slot 0's (the person's seat, tribe 4, `flags` 7) in run53's
lobby, read off our own built start:

| package | frame | `group` | command | why this one |
| --- | --- | --- | --- | --- |
| 2 | 30 | `[0]` (the Scout) | `move_to` (5880, 31896), `set_angle` 0, `angle` 0, `orders` 1 (`MOVE_TO`), `queued` 2 (`QUEUE_NEW`), `form`/`width` −1, `disembark` 0 | 2,400 units due east over open grass; the field values are the 2017 sample's right-click but `queued`, which is a plain click's |
| 3 | 60 | `[2000]` (the Village) | `queue_up` `type` 50 (Citizen), `num` 1 | the first thing a person trains; 25 food against 200 on hand |
| 4 | 90 | `[1]` (a Citizen at the Woodcutter) | `build` (3552, 29856) ×2, `type` 417 (Farm), `queued` 2 | a person's usual first building: 52 timber against 200, available to slot 0, and the nearest site to the capital our placement check (`blocked_site`) calls clear on a 192-unit grid; the citizen nearest it builds |

Each package is a `group` (3 + 2 bytes) and one command: 27, 14 and 30
bytes. `the_minted_packages_round_trip…` writes the file, parses it back,
re-writes it byte for byte, decodes each payload to the script's commands
and checks every object, type, price and the site against the built start.
Seen red: the stamps minted from 3 (`frame, play, valid, stamp` lists
part at package 2).

### 9.2 The pump

`input::Stream::pump` is the turn pump's stream: a `group` sets the
issuer's selection, and `move_to`, `queue_up` and `build` act on it
through `group_move_to`, `group_queue_up` and `group_build`, the entries
the golden chapters issue (`CommandPackage::process_all@0094c500` walking
each package to `process_group`, `process_move_to`, `process_queue_up`,
`process_build`). Every other command takes `Stream::new`'s arm, and
`Stream::new` is unchanged, so no capture replay's pin moved. The two
modes could be one only by moving run7's pins (its three `queue_up`s,
which `new` skips); that is not done here. SEAM: each entry pushes its
own group, so a package with two commands behind one `group` pushes two;
the minted script never does.

`the_pump_moves_our_walk_in_exactly_the_script_s_places` walks the built
start under the first k orders and the first k + 1, and compares the two
`Sim`s whole on the frame after order k + 1 (`PUMPED_PLACES`): on 31 they
part on the Scout `0/0` and the move's scratch (group pool, path search);
on 61 on the Village `0/2000`, the stock, slot 0's tech record and the
roster's muster; on 91 on the builder `0/1`, the site `0/2007`, the Woodcutter
`0/2001` the builder left, the city and farm lists, the footprint's tiles
and the stock. Nothing else. Comparing against the order-free walk instead
would not isolate them: the move moves the draws on 41, and every later
frame differs everywhere. Seen red: `Stream::new` in place of the pump
leaves 61 and 91 empty and moves the Scout without a group.

### 9.3 The takes

The click-free lane, §8.3's line with the minted file (`docs/RUNS.md`
run1561a, run1561b):

- **run1561a**, `end:MISC,UNITS=3,BUILDS=7`, 300 frames: 33.1 s, exit 0,
  301 frames, seed 12345.
- **run1561b**, `end:MISC`, 2,400 frames: 177.0 s, exit 0, 2,401 frames,
  12.0 frames a second.
- **run1561**, `end:MISC`, the game's whole length (the driver's take):
  1,707.9 s, exit 0, 24,001 frames, 11.0 frames a second.

Against run53's live game of the same lobby, the playback's word is
identical to frame 40 and parts on 41 (`rngcmp.py`: 46 identical of
2,401): the orders reach the original's draws.

`the_original_s_playback_of_the_minted_file_walks_in_lockstep` walks the
built start under the pump against each take, as §8.3's walk
(`MINTED_WALKED`):

- run1561a: draws agree on **300 of 300** frames, count and sequence;
  **299 records compared whole, none parted.**
- run1561b: draws agree on **2,400 of 2,400**; one record, none parted.
- run1561: draws agree on **24,000 of 24,000**, count and sequence; one
  record, none parted. Seen red first: the row pinned `(0, 0, 0, 0)` printed
  `(24000, 24000, 1, 0)`.

**The value diff: nothing parted.** And because two sides that both
ignored an order would agree, what each order did is read on both sides
and pinned (`minted_effects`), on 31, 61, 91 and 299: the Scout at
(3514, 31896) with its first order's target (5880, 31896), then at
(4534, 31896), (5554, 31896), and on 299 on its point with no order; the
Village's live queue `[50]` on 61 and 91 and empty by 299, a citizen
trained; the site `0/2007`, type 417, at (3456, 29760) from 91 (the
original snaps the drop point where `snap_center` does); the builder's
list `gather`, then `move` and `build` on 91, then `gather` on 299, farming
what it built. Seen red: the dump side's live queue read one slot long
(`[-1]` on 31, `[50, 0]` on 61).

**Made to fail** (`our_walk_with_one_order_withheld_parts_at_that_order_s_frame`,
`WITHHELD`): our walk with one order withheld, against run1561a's playback
of the whole script, parts first on that order's frame plus one:

| withheld | first record | what parted, ours against theirs | draws part |
| --- | --- | --- | --- |
| the move (30) | 31 | `0/0` position (3480, 31896) against (3514, 31896); its order list 0 long against 1 | 40 |
| the `queue_up` (60) | 61 | `0/2000` `queued` 0 against 1 | 158 |
| the `build` (90) | 91 | `0/1` position (4008, 28296) against (4023, 28316); orders 1 long against 2; the Market `0/2006`'s `city_down` −1 against 2007 | 296 |

The draws' frame is `Built::frame_sites`' (the frame before the
gamelog's); the move's 40 is the same frame the original's own word
parts from run53 on.

### 9.4 Confidence, and what is not established

- **Diff-backed**: the package layout a minted file uses (the original
  opens it and plays every package); that a recording's `group` +
  `move_to`, `queue_up` and `build` reach the same mechanics as the
  golden chapters' console lines, with the same arguments, on the frame
  `crate::input`'s convention names (each order's effect is on `f + 1` on
  both sides, and its absence parts there); 300 frames of records and
  2,400 of draws.
- **Read, not diffed**: that `valid` 0 on a later package is what the
  original's own single-player recordings hold (`docs/COMMANDS.md` §2,
  confirmed on the 2017 sample's 21,883 records; the playback does not
  read it as far as this take shows).
- **Not established**: a package with two commands behind one `group` (the
  pump's seam above); the `num = 0` reuse of a previous selection on
  playback; `queued` other than 2, `orders` other than 1, any
  `set_angle`; a `build` drag (`x2`/`y2` ≠ `x`/`y`); a site the original
  refuses; orders from a second slot; any command beyond the three. ~~The
  full-length take (run1561, the driver's) is not yet run: past 2,400
  frames only the draws of 4058's walk are known for this lobby.~~ Run:
  run1561 above, 24,000 of 24,000. Past frame 299 it compares draws and
  the closing record, not every frame's records.

### 9.5 The orders' files on state (item 4884)

Step 4's files — one per order a person gives, twenty-seven of them, items
4149 to 4383 — were held in lockstep by draws and the dump's records
(`Recording:`), never on the twelve state checksums (DECISIONS 166 §4).
`diff::recording_orders` scores them there.

**The declaration** (`ORDERS`, committed before any take, `2994212d1`):
each file, the run that played it in lockstep and that take's window (its
receipt's `end_frame`: 300 for the right press, the box and the main-view
click; 6,900 for the attack and the follow; 7,000 to 8,500 for the rest;
24,000 for the first click), and the run that takes its sums to that
window — run1860 for the unqueue (the pass's), run1862 to run1887 in
order for the other twenty-six. The test holds the table to the disk and
each row to its lockstep receipt's file, bytes and window; seen red with
the rally's window bent to 6,999. run1603 and run1615/1615b hold sums on a
packet's window only and are no file's take.

**The takes** are §9.3's line with `--tracer-def RON_CHECKSUMS`, one a
file, each scored by `checksum::playback` on every state of its window
against `SCORES_ORDERS`, the found column pinned once (from the gather on, on the follow's tree, `25d9e4e76`). The line is
`ORDERS_LINE`, files whole of files taken:

| file | sums | states | as found | now |
| --- | --- | --- | --- | --- |
| clicked | run1862 | 24,001 | whole | whole |
| right-pressed | run1863 | 301 | whole | whole |
| boxed | run1864 | 301 | whole | whole |
| clicked-main-view | run1865 | 301 | whole | whole |
| attacked | run1866 | 6,901 | whole | whole |
| followed | run1867 | 6,901 | units 6,705, first 6705 | whole |
| unqueued | run1860 | 7,001 | units 6,705, first 6705 | whole |
| gathered | run1868 | 7,001 | whole | whole |
| chatted | run1869 | 7,001 | whole | whole |
| paused | run1870 | 7,001 | whole | whole |
| rallied | run1871 | 7,001 | whole | whole |
| marketed | run1872 | 7,001 | whole | whole |
| city-gathered | run1873 | 7,001 | whole | whole |
| repeated | run1874 | 7,001 | whole | whole |
| renamed | run1875 | 7,001 | whole | whole |
| hotkeyed | run1876 | 7,001 | whole | whole |
| garrisoned | run1877 | 7,001 | whole | whole |
| buildmasked | run1878 | 7,001 | whole | whole |
| came-out | run1879 | 7,001 | whole | whole |
| stanced | run1880 | 7,001 | whole | whole |
| toggled | run1881 | 7,001 | whole | whole |
| disbanded | run1882 | 7,001 | whole | whole |
| auto-explored | run1883 | 7,501 | whole | whole |
| picked | run1884 | 7,501 | whole | whole |
| arms | run1885 | 7,501 | groups 6,861, first 6861 | whole (4904) |
| transport | run1886 | 7,501 | groups 6,861, first 6861 | whole (4904) |
| repair | run1887 | 8,501 | groups 6,861, first 6861 | whole (4906) |

**The follow's leaf** (6705, both files): the follow consumed on 6704
gives slot 0's Scout `0/0` a `FOLLOW` of `1/0`. run1861's ranges on 6705:
theirs' unit record 0 holds three ranges ours had not, call sites
`486b68`, `486b80`, `486b8e` — `00 00 00 00 01 00 00 00 06 00`, `04`, and
the same ten — and the emitter walked no range for a follow.
`FollowOrder::walk_data@00486b50`'s listing walks its own `oxx`, `whose`,
`uid2` (`+0x14..+0x1e`) first, the flags byte through the vbptr, then
`TargetOrder`'s `ox`, `whom`, `uid` (`+0x8..+0x12`): the reverse of the
guard's. Built (`checksum::units`, `FOLLOW_FIELDS`); 0 ranges differ on
6703..=6706; the two files whole (`a_follow_walks_its_own_ten_bytes_then_its_flags_then_its_target`;
the arm removed, both pins red).

**The Move pick's leaf** (6861, item 4904): on 6860 the Move pick's ground order sends Citizen `0/1` (`+0xaa` 9, a
Citizen's `init_form`) to (5148, 30423) with `form` 0 and `width` 50 (`script::ARM_MOVE_FRAME`). run1888 holds the arms
file's groups ranges to 7,500: on 6861, groups range 21, record 3, `form` ours 9, original 0, every other field
agreeing. `CommandPackage::process_move_to@009497c0` hands the command's `form` and `width` bytes, sign extended, to
`Group::action_move_to@0070fba0` and on to `action_move_near@00704990`, and `:346`–`357` take them unless `form` is 9
or −1 (then `GroupData::get_form`, clamped up to 0) and `width` −1 (then `get_form_mod_option`). Ours took the −1 arm on
every call. Built (`Sim::group_action_move_formed`, through the split and `QUEUE_FIRST` recursions as `:197`, `:201`
and `:281` pass them; the replay's `input::group_move_to` passes the command's two bytes, the golden issuer lines −1);
0 ranges differ on 6858..=7500; arms and transport whole
(`a_move_s_own_form_and_width_stand_and_only_9_or_minus_1_take_the_group_s`).

**The army's slot is one record** (6921, item 4906): repair parted on groups at 6921, ours 1691220820 against
2342517245, the frame after `WOUND_FRAME`'s `play` 1 package sends who=1's Bowmen `1/24`–`1/26` at slot 0's Capital.
run1914 holds the repair file's groups ranges to 8,500 (`RNG_MASK=0x20u`). On 6921 the record that parts is 65, not
64: 64 (the package's group, three members, `stamp` 6920) agrees, and 65, who=1 army 1's group, reads `num` 3,
`stamp` 6079, `role` 1379328, `speed` 26 in ours against `num` 0, `stamp` 6920, `role` 0, `who` 0 in the original.
`Groups::push_group@0070f9e0` kills each member out of the group its `+0x80` names (vslot `+0x10`, `Group::kill`), and
the kill that empties a record runs `Group::clear(-1)`. Ours did kill them out of army 1's group, but on 6079 the
Bowmen had been pushed onto slot 1 and joined there by the army through `push_group`'s equal arm, and the `Pushed`
entry stayed beside the army's group as a second copy of the one record. The groups line printed that copy once the
army's emptied. The record then takes three more writes, each read off run1914 and built in turn:

- **6921**: an army's join that takes slot `s` retires the `Pushed` entry on it (`Sim::army_add_unit`), as
  `push_group_slot`'s army arm (item 4746) already did.
- **6994**: on 6993 `1/30`–`1/32` are pushed onto slot 1, whose record army 1 still lists with its link −1 (`Group::kill`'s
  `clear(-1)`; `Army::normalize@006f9b50`'s `remove_group` asks the record to name the army, so it stays) and its recount
  0. `get_open_slot` hands the slot out and `copy_group` writes that record. Ours seated a second `Pushed` entry, and
  the army's join on 6994 `Group::add`ed into its own copy, reading `stamp` 6994 against 6993. `push_group_slot`'s army
  arm now takes an unlinked emptied group too.
- **6995**: `Object::get_army@00649d70` answers the record's `army` (`+0x8`) only when it is `>= 0`. With the link at
  −1, the joiners' `add_to_army` finds and normalizes the army (`role` 1379328, `speed` 26), and `Army::member`
  returns before any add. Ours' `Sim::army_of` asked only the list, answered army 1 and returned. It now tests the link.
- **7163**: `Army::send_here@006f98a0:48` writes the army's id into every populated record before its move (as
  `do_forming@006f43c0:39` does). Ours' `army_claim_record` cleared `adopted` alone. It now writes the link back
  (`army` 1 on 7163).
- **The pathfinder's `army` mode** reads the link too (`706178`..`70619f`), not the seat: chapter 62's Scout keeps
  the plain search; chapters 128 and 129 lose their `1/0` rows of 1021 (4000a, 4005a).

0 ranges differ on 6000..=8500; repair whole, 8,501 of 8,501 states on all twelve lines
(`an_army_s_slot_is_one_record_through_a_kill_a_push_and_a_claim`).

**The line: 27 of 27 whole, all taken** (`ORDERS_LINE`).

**Not established**: `oxx`, `whose`, `uid2` are the leader again here, as
`Unit::add_follow_order@005e3f60` writes them; `do_follow`'s swap onto a
container is not carried, so a follow of a unit inside another would walk
the leader where the original walks the container.

## 10. Recording the live window

`client --record OUT.rcx --play` opens the lobby page. Starting the page
builds the recording header from the selected choices and a matching local
donor using §8.2. The client issues slot 0's opening preferences to the
runner at frame 0. The first interactive frame defaults to 1. An explicit
`--frame N` opens on the state reached after the first N ticks, each of
which is still part of the recording. The recording supports a human in
slot 0. The exercised lobby is Great Lakes, seed 12345, tribes 4 and 11.

The recorder receives each order that the window sends to the turn pump.
Events issued between simulation ticks share a package in input order.
When paused, the frame stands still and the next turn can have another
package with that frame. The 512-byte cap applies to the whole package.
A refused order restores the input state and does not reach the sim.
Closing the window applies a final waiting order when the game is
running. Closing during a game pause saves through the last completed
tick and reports any inputs still waiting for resume. The completed
file is published at an unused path. Cancelling on the lobby page before
Start writes no recording.

The local replay check reads the saved header, builds the start and pumps
the file's decoded commands. On every state from 0 through the closing
frame inclusive it compares all twelve lines to the original's first
checksum set tagged one frame earlier (setup is −1). A held wall, shot or
death whose bytes we cannot emit is reported as `unemitted`. Each line
reports its agreeing states and the values on the first differing state.
Exit 0 means all states agree, 1 means a measured difference, and 2 means
the comparison could not complete.

```sh
cargo run --release -p rondata --example score_recording -- /path/to/install OUT.rcx /path/to/rontrace.log
```

For a native capture archive, pass its map directory in the same position. This
works with a person's recording whose last package carries orders, and with a
game that ended before a minted file's closing package.

```sh
cargo run --release -p rondata --example score_recording -- /path/to/install GAME.rcx /path/to/run/map-14
```

The directory supplies `receipt.json`, `rontrace.log` and, when retained,
`rontrace.ranges`. The command checks the recording's SHA-256, the successful
lifecycle and map receipt, the native frame sequence and closing count, the
detach record and checksum summaries. It compares the twelve lines on every
observed state from setup. Output distinguishes a scheduled capture window,
the recording's closing package and a verified early ending. Exit 0 applies
only to the stated interval. An invalid receipt or incomplete trace exits 2.
When the take holds sums and lines part, the last line printed is `one take
for every parted line:` with the capture arguments that keep those lines'
ranges and no others (`playback::joined_take`, DECISIONS 148 §4).

The first differing state names every line tied there. Each line's first
mismatch gives both checksums. With ranges from that take it also gives the
first differing range in fold order, our record and field, the byte offset
and both values. Field decoders are shared with the packet tests. Range
headers must match the checksum sets, and the original bytes used in a
diagnosis must reproduce that line's Adler. If the bytes are unavailable,
the report gives the state, trace frame, mask and capture window for a
follow-up on the same recording. The range hook records from setup until
the endpoint or its size cap. `--log-window` selects the native text dump.

In the short window take, two actions on frame 30 moved scout 0 to
(3281, 33851) and queued type 50 at building 2000. The 59,249-byte file
rebuilds byte for byte. All twelve lines match at states 0 through 427.
Changing only the move's X coordinate to 3409 parts units, groups and guys
on state 31, and world on 34.

The longer take closed on 9475 (10 minutes 31 seconds by the game's clock).
The scout disbanded on 8407. At state 8408 the original holds two death
records for object 0/0, pieces 371 and 13043, both with first frame 8407
and animation 15. Their Adler is 826547225. Item 4362 first reported an
unemitted line here. Item 4363 matches both occupied records byte for byte.
The dog leaves at state 8567 and the scout at 9094. Deaths agrees on all
9,476 states, up from 8,790. On the item 4363 tree, all twelve lines agreed through state
9210. Units and groups first differed on 9211 and finished at 9,211 and
9,470 agreeing states respectively. Item 4364 matches both lines through
the close. All twelve agree on every one of the 9,476 states. The units
comparison now includes all six attack orders and the new group receives
its role and speeds at the original boundary (CHECKSUM §17, ARMY §12).
The regression checks both whole games, including the closing state.
RECGAME §8's rule section requires a donor. The long game's death came
from the disband command.


### 10.1 The first recording with both sprite pools occupied (item 4365)

Window A starts on Great Lakes, seed 12345. The human selected object 2 and
issued an order on object 1/27 at state 9500. Both engines replay the saved
file through state 11720. The ordinary shot pool is occupied on 9426–10273
and the casualty pool on 9745–10896. Both lines match the original through
clearance and closing. The leaders line gains 350 states from the corrected
sprite timing. Units first differ at 9416 and buildings at 9452, both in
their flags. The immutable baseline, recordings and capture receipts are
in the item 4365 entry in RUNS.


Item 4366 closes the two flag differences. On state 9416 the only differing
unit byte was object 1/29's first flag, 17 versus 145. On 9452 the only
differing building byte was object 0/2004's first flag, 7 versus 23.
The independent take includes both sides of each boundary. All twelve
lines now agree throughout the 11,721 states, including the closing one.


### 10.2 A second combat recording on another seed (item 4367)

The seed-123 game has a separate input package at 9000 and closes at
14437. On the pre-batch branch, eight lines agreed throughout. After
item 4366 only ammo differed, on 359 states. Sweeping piece 120 on the
first game's snapshot closed those differences (COMBAT §22.6). The
original and the sim now agree on twelve lines for all 14,438 states.
The raw test compares the complete ammo and casualty pools on all states,
including the 680 and 1,019 occupied states respectively. The old packet
score of 562/1,053 and the frame-91 score of 8/12 both hold.


### 10.3 Parity held out: eight lobbies named before the original plays them (item 4413)

DECISIONS 144 §2 names the games by a rule fixed before any take: rows 0,
20, 40, 60, 80, 100, 120 and 140 of the 161 lobbies in the order `Start:`
counts them (`lobby::lobbies_on_disk`, as
`every_lobby_s_start_built_from_its_choices` enumerates it), each at its own
seed, the human idle, 6,000 frames. `diff::held_out::HELD_OUT` writes each
row out (its first capture, the `GAMEINFO` lines, each `PLAYER` row and a
digest of the whole block), and
`the_held_out_eight_are_the_rows_the_rule_names` holds it against what that
order yields, so the set cannot drift silently. The commit that pinned the
table, before any recording, is the declaration; the journal quotes it.

Each game is recorded by the client from its own lobby page, played by the
original under the checksum hook as `run1700 + k`, and scored by
`checksum::playback`. A game's first score (states agreeing per line, the
first parting with both values) is pinned as found and never re-pinned in
place: a fix moves a second column.

As found (item 4413, 2026-11-19), all eight taken, none whole: 64 of 96
lines agree on every state. The queue's `Parity held out:` line is held to
`SCORES` by `the_handoff_s_parity_held_out_line_is_the_pinned_scores`
(DECISIONS 145 §1). Two kinds of game came out.

- **The Ancient starts** (rows 0, 20, 120, 140) play to 6000. Rows 0, 20
  and 120 agree on ten lines on all 6,001 states; units parts first on
  2990, 3694 and 2694 and agrees again later (5,435, 5,073 and 4,815
  states), and guys parts on 3 or 4 states. Row 140 (difficulty 4) parts
  units for good on 1568, guys on 7 states, and leaders on setup's set
  alone (6,000 of 6,001).
- **The later starts** (rows 40, 60, 80, 100: Medieval, Gunpowder,
  Enlightenment, Information, each with `STARTING_RESOURCES 7` and
  `DIFFICULTY 5`) the original ended itself on 4973, 4074, 3836 and 3330,
  with our walk not over. They part for good early: row 40 groups 711 and
  units 1858; row 60 leaders 969 and units 1055; row 80 world on setup's
  set and units 2239; row 100 world 134 and units 1611. Seven, five, eight
  and five lines are whole.

The second column, since: rows 40, 80 and 100 moved on the groups line
with the tranche's packet fixes (66 of 96 lines now). The original refused
none of the eight client-recorded files. `SCORES` holds every value;
`docs/RUNS.md` run1700 to run1707.

**What it has not established.** The take holds sums, so no parting names
its leaf until a ranges take of the same file (items 4435, 4436). Why the
original ended the four later starts is not read from theirs: our walk of
row 100 has the computer's army at the human's burning capital on 3000,
which suggests a conquest and is our side only. All eight seat two
players with no team (DECISIONS 145 §2).

**Row 80's world line, by leaf (item 4436, run1720).** A ranges take of
row 80's file to its end (run1704's line under `RON_RANGES`,
`RNG_MASK=0xfffu`) names the leaf of the world line that parted on every
state: on state 0, section 6's tile masks (range 3624), eleven tiles
where the original holds bit `0x4` (`tile::BEHIND`) and ours does not.
They are the third ring the Chinese Town `1/2000` hides (corner (217, 81),
7 × 7): Large City's `BEHIND_HEIGHT` 3, where ours marked the Small
City's 2. `Setup::build_cities@005ab910` converts a Chinese village to a
Large City between `Build::init` and its start, so `Wall::start` marks
three rings; ours converted at `Build::activate`'s head, after the start
(`docs/START.md` §7.2). Built in `Setup::chinese_start_city`: row 80's
world 0 → 3,837 of 3,837 (`SCORES[4].moved`), nine lines whole of twelve
before and ten now; units 2239 and builds 2376 remain. Diff-backed by
run1720's ranges; the other seven rows did not move.

**The Ancient starts' first units parting, by leaf** (item 4435, run1716,
diff-backed). run1716 is row 120's file played again under the ranges hook.
On 2694 the computer's transport barge `1/15` (type 320) is born holding a
move. Its `collide_frame..play` range reads `form` (`+0xaa`) as 0 on theirs
and −1 on ours. Every other byte of the units line agrees on that state.
`Unit::init@00612100:81`–`86` writes `form` 9 for the four citizen ids and 0
for every other type. This crate's `transport_boat` skipped that write and
kept `Unit::new`'s −1. It now writes it, and so does the dock gull's birth
beside it. Rows 0 and 20 parted on the same birth: barge `1/15` on 2990 and
barge `1/14` on 3694, each the first parting state. In the second column,
units moved 4,815 → 5,861 on row 120 (first 2694 → 3250), 5,435 → 5,998 on
row 0 (2990 → 3157) and 5,073 → 5,997 on row 20 (3694 → 4180). On rows 0
and 20 units now parts only where guys does. Row 140 (units on 1568) did
not move. `row_120_s_barge_is_born_with_form_zero_on_run1716_s_ranges`
holds every units range on 2694.

*Not established*: ~~what parts on 3250. On row 120, units and guys both part
first on the figure of the scout `1/0`, the barge's passenger. On 3250 both
sides put it at (19080, 39768). Theirs also moves the figure's `last_x`,
`last_y`, `last_z` and `last_angle` onto that point, and ours keeps the
values from before it moved. Guys agrees again on 3253. Units disagrees on
140 states, so something more parts it after 3253, and that cause is not read.~~
Answered by item 4439, below: the passenger's landing writes its figures'
`last`; the later units parting is on 5864.

**A passenger lands with its figures' `last` on its seat** (item 4439,
run1716, diff-backed on row 120). `Unit::come_out@00617c10:519` seats a
passenger with `set_new_location(…, 1, 1)`, which copies each figure's point
and `z` into `last_*` (`Guy::set_new_location@005d86f0:66`–`70`); its tail's
`set_angle(…, 1)` (`:629`) writes `last_angle` (`Guy::set_angle@005d9010:13`–`16`).
`land_tail` wrote none of it. On 3250, run1716's units range 159 (the scout
`1/0`) read `last_x`, `last_y` 19080, 39768 theirs, 30849, 41470 ours. Rows 0
and 20 became whole; the rest it moved is journal 4439's.
`row_120_s_scout_lands_with_its_figure_s_last_on_its_point_on_run1716_s_ranges`
holds every units and guys range on 3250.

*Not established*: ~~what parts row 120's units on 5864, to the end. run1716
names it: range 1139, record 35, `collide_frame..play`, byte 90,
`cavarch_o` ours −1, theirs −2 (unread).~~ Answered by item 4443, below: the
units line now folds the −2 this crate already held. Whether rows 0 and 20's partings
were this cause rests on our walk and on the sums agreeing; neither has a
ranges take. A unit leaving a building (`garrison.rs`'s `come_out_place`)
takes the same `set_new_location(…, 1, 1)` and is not given the write; no
score parts on it yet.

**Row 100's world line, by leaf (item 4441, run1721).** A ranges take of
row 100's file to its end (run1705's line under `RON_RANGES`,
`RNG_MASK=0xfffu`) gives the leaf of the world line that parted on state
134. It is section 6's tile masks (range 3624), two bytes: `tile::BAD_PATH`
sits on (211, 108) in ours and on (208, 111) in the original. Both are
blocked corners of the computer's University `1/2006` (`0x1a4`, 4 × 4,
corner (208, 108)), started on frame 133. Blocking a tile clears its own
`BAD_PATH` and sets it on its neighbours, so which corners keep the bit
depends on the walk order. `BuildType::mask_me@006312a0` walks the footprint
column by column and ours walked it row by row (`docs/PATHFINDER.md`, the
`tcost` paragraph). Built, row 100's world goes 134 → 2,618 of
3,331 (`SCORES[5].moved`). It parts next on 2618, the state ammo parts on:
range 1392, record 1368, `cell`, byte 20, ours 0x02, theirs 0xff. Units
still parts first, on 1611: range 1170, record 31, `cavarch_o` ours −1,
theirs −2, the leaf rows 80 and 120 part on. Diff-backed by run1721.

**Row 60's leaders, by leaf (item 4444, run1722).** On 969 who=1's seven
`resource_cap` words are ours 2400, theirs 3200: its republic, taken on 968,
reaches theirs' caps the next frame (`calc_resource_caps@006ce900` runs every
frame) and ours only at reassembly, on 976 (`docs/ECONOMY.md`). Read every
frame, leaders is 4,075 of 4,075 (`SCORES[3].moved`); the row parts first on
1055, `cavarch_o`. Diff-backed by run1722.

**The units line folds `cavarch_o` −2** (item 4443, diff-backed on rows 80,
100 and 120). `Unit::cavarch_fight@005ff4b0:34` writes `0xfffe` after two
empty searches. The sim held it (`cavarch_idle`); the units range wrote −1.
run1716, 1720 and 1721 name the leaf (ours −1, theirs −2): row 120 on
5864, range 1139 (MLRS `1/35`); row 80 on 2239, range 3003; row 100 on 1611,
range 1170. Row 120 is now **whole**; units also moves on rows 40, 60, 80,
100 and 140 (journal 4443); row 60 parts first on 1561. With 4444: 3 of 8, 74 of 96 lines.

~~*Not established*: rows 80 and 100 next part units on `des_angle` (`+0x58`):
run1720 on 2367, range 2407; run1721 on 1793, range 1581. Unread.~~
Answered by item 4448.

**Row 60, whole** (4473, 4476, 4480): a push zeroes the empty last
slot's `ox`/`oy` (GROUPS §36.2); a dropped cavarch target keeps its uid (AI
§134.3); a `DETECT` building lights `seen3` (VISION §4).

**Rows 100, 10 and 130's deaths, whole** (4478, run1721): the nuke strikes in
`Objects::find_units@0065a620`'s order (PRODUCTION, the nuke).

**Row 100's units, whole** (4491, run1721 2758): the units line walks a
strafe's own ranges (CHECKSUM §18). ~~Ammo 3210 is the row's last parting.~~
Moved by 4495.

**Row 100's ammo, 3210 → 3312** (4495, run1721 3210): the Jet Fighter's
guided round walks `calc_from_dir`'s spline in the sizes of the recycled
`Spline` the nuke left (CHECKSUM §18.1). ~~Ammo 3312 is the row's last
parting.~~ Moved by 4497.

**Row 100, whole** (4497, run1721 3312): a bomb's round carries the
`accuracy` its pool slot's last round left, the Strategic Bomber `1/83`'s
260 in slot 2 (CHECKSUM §18.2).

## 11. Parity held out, second: eight more lobbies named before the original plays them (item 4462)

DECISIONS 145 §2, 2026-11-20. Rows 10, 30, 50, 70, 90, 110, 130 and 150 of the same order, declared
in `HELD_OUT_SECOND` (`d6adb6cf7`) before any file was recorded, each
recorded idle by the client's page to 6000 and played by the original as
`run1730 + k` under the checksum hook. The scores are pinned once in
`SCORES_SECOND`. Its found column replaces the first's as the estimate:
**1 of 8 whole, 65 of 96 lines** (the first's was 0 of 8, 64 of 96).

| row | run | lobby | states | whole | lowest first parting |
|---|---|---|---|---|---|
| 10 | run1730 | Lakota peace, ages 8..7, `RUSH_RULES 10` | 6,001 | 4 | builds and world 537 |
| 30 | run1731 | East Indies, Industrial | 4,548, ended on 4547 | 8 | world 1662 |
| 50 | run1732 | Great Sahara, Gunpowder | 4,455, ended on 4454 | 11 | groups 3352 |
| 70 | run1733 | Great Lakes, Medieval | 5,141, ended on 5140 | 11 | world 5054 |
| 90 | run1734 | East Indies, Ancient, difficulty 0 | 6,001 | 10 | units and guys 4021, one state each |
| 110 | run1735 | East Indies melee, Information, three seats | 6,001 | 5 | groups 1608 |
| 130 | run1736 | East Indies all-tech, ages 8..7 | 4,731, ended on 4730 | 4 | builds and world 553 |
| 150 | run1737 | Great Sahara, difficulty 4 | 6,001 | **12** | whole |


**Row 90 is whole** (item 4470, `SCORES_SECOND[4].moved`). run1738, the
ranges take of its file to 6000, names the leaf on 4021: units range 498
and guys range 150, the computer's transport barge (record 14, type 320)
born that tick, its figure's `last_angle` ours 1431655765
(`Angle::INITIAL`), theirs −609026048, its `angle` agreeing.
`SpellType::cast_transport@00670db0` turns the boat with
`Unit::set_angle(boat, caster +0x50, _, 1)` (`671027`–`67104f` push the
snap), and `Guy::set_angle@005d9010`'s snap writes `angle` and
`last_angle` both; the view had written the movement's facing alone.
The same fix moved the guys lines of rows 10, 30, 110 and 130 and the
first battery's row 40 (`docs/journal/2026-11-20-item-4470.md`); the
battery reads 4 of 8 whole, 76 of 96 lines, with 4480's row 70.
The original refused none of the eight files. Row 110 is the only row of
the sixteen with three seats, and it is played as its lobby stands.
`docs/RUNS.md` run1730 to run1737 holds every value; the pins hold both
sides of every first parting.

**Reach** (DECISIONS 147 §2). A game or a line is whole or it is not, so
the two counts read the batteries alike. The states a game runs before its
first parting, summed over a battery, of all its states, read 27 % on the
first as found (11,192 of 40,221) and 53 % on this one (22,788 of 42,879).
Both parsed lines carry it (`held_out::queue_line`). The third battery is
rows 5, 25, 45, 65, 85, 105, 125 and 145, named before any take (item
4487), taken when this one reads 4 of 8 now.

**Rows 10 and 130's builds are whole** (item 4483, `SCORES_SECOND[0]` and
`[6].moved`). run1739, the ranges take of row 10's file to 6000, names the
leaf on 537: builds range 746, the computer's SAM `1/2012` (`TypeIndex`
`0x20d`) finishing that tick, `job_counter` ours 0, theirs `0x40000000`,
every other byte of its record agreeing. `Wall::activate@0063e4b0:54`
zeroes both counters, then asks the type `is(0x20b, 0)` (`63e54d`–`63e57f`
push `0` and `0x20b` before the type's `+0x60`), AIRDEFENSE's line, and
sets `job_counter` to `0x40000000`; no later frame of the take changes it.
This crate's `Sim::activate` zeroed it alone. The same fix moved row 110's
builds 4221 → 5577 and the third battery's row 105 builds whole. The world
parting the two rows shared was 4480's `seen3`, and the leaders partings
behind it (1576, 1376) were 4499's `reg_gatherers`. Their next partings are
units, 1747 and 2354: on row 10 units range 1192, record 37, `inside_down`
ours −1, theirs 38.

*Not established*: ~~row 130's units parting is not read~~ (4508, below); the AIRDEFENSE counter's readers in the original are not listed,
since no take's value of it ever moves.

**Row 10's world is whole** (item 4504, `SCORES_SECOND[0].moved`, world
5,995 → 6,001). run1739's leaf on 2365: world range 6920, record 3039
(cell (39, 50) of the 60-wide map), `block.present` ours 1, theirs 0.
who=1's `1/43` (TI 104) steps (632, 813) → (633, 814) inside a freed
cell, and `CollCheck::move_unit@00682ad0`'s one-block form returns on the
null block, where this crate allocated it (`docs/COLLISION.md` §2.4).

**Row 10's leaders are whole** (item 4516, 5,801 → 6,001): a casting
citizen is an `xport` peasant, `docs/AI.md` §58.7.

**Row 10's units and guys are whole** (item 4522): two Attack
Helicopters set apart keep `dest_angle`, `docs/PRODUCTION.md`, "The
push's angle". **Row 10 is whole** (item 4523, ammo 5,962 → 6,001): a
falling aircraft's round, `docs/CHECKSUM.md` §18.4.

**Row 130 is whole**, from run1754's leaves: the bomber `1/158` searches
round itself (item 4508, `find_new_bomber_target@005eb960`), 4522's
helicopters, the Kremlin's spy-due `leader_flags & 0x10000000` (item
4520, leaders range 128), and its spy `1/169`'s `unit_masks2 & 0x400`
(item 4524, `Build::process@0061edf0:320`; units range 4183 on 4583).

### 11.1 Parity held out, third: rows 5 to 145 (item 4487)

DECISIONS 147 §2, 2026-11-21. Rows 5, 25, 45, 65, 85, 105, 125 and 145 of the same order, declared in
`HELD_OUT_THIRD` (`4a1b901a7`) before any file was recorded, each recorded idle by the client's page to 6000 and
played by the original as `run1743 + k` under the checksum hook. Each is the human against one computer, as its
lobby stands. The scores are pinned once in `SCORES_THIRD`, on `1f300eaa0`'s tree; this found column is the
estimate now: **5 of 8 whole, 90 of 96 lines, reach 88 %** (38,662 of 43,758 states), where the second read 1 of
8, 65 of 96 and 53 %, and the first 0 of 8, 64 of 96 and 27 %.

| row | run | lobby | states | whole | first partings (state) |
|---|---|---|---|---|---|
| 5 | run1743 | Great Lakes, difficulty 4 | 6,001 | 11 | ammo 4805 |
| 25 | run1744 | Himalayas, difficulty 0 | 6,001 | **12** | whole |
| 45 | run1745 | Great Sahara, Classical | 6,001 | **12** | whole |
| 65 | run1746 | Great Sahara, Enlightenment | 4,046, ended on 4045 | **12** | whole |
| 85 | run1747 | Great Lakes, Industrial | 4,472, ended on 4471 | 11 | groups 3831 |
| 105 | run1748 | East Indies, Modern | 5,235, ended on 5234 | 8 | leaders 1976, units 2983, groups 4355, builds 5162 |
| 125 | run1749 | Islands, toughest | 6,001 | **12** | whole |
| 145 | run1750 | Great Sahara, difficulty 3 | 6,001 | **12** | whole |

The merged tree after the take (`cc9ffc8b3`: 4478, 4489, 4490) moves none of the eight. The original refused no
file. In the three games it ended itself, our walk holds no `game_over` by that tick (`over: None`). `docs/RUNS.md`
run1743 to run1750 holds every value, and the pins hold both sides of every first parting.

**Row 85's leaf (item 4493, run1751, the ranges take of run1747's file).** State 3831, groups range 86, record 68
(who=1's slot 4, army 3), `id..march`: `num` ours 4, theirs 3; `list` ours `[117, 119, 120, 121]`, theirs `[117,
119, 120]`. On 3830 army 3 moves, and `Form::categorize`'s `Group::sort` kills the follower-first squad `1/119..1/121`
(only `1/121` listed, so only its `+0x80` is cleared) and re-adds it whole. A follower's `GROUP_MOVE` then refreshes
its order, and `Group::refresh_group_order@00713a50` opens with `normalize`, which prunes the member whose `+0x80`
no longer names the group. This crate's refresh ran only the speed tail; it now prunes a seated group
(`Sim::group_refresh_order`, `docs/GROUPS.md` §23.4). Row 85 is whole: **6 of 8, 91 of 96 lines**. No other row of
the three batteries moved. `row_85_s_refresh_prunes_the_member_its_sort_unpointed_on_run1751_s_ranges` holds every
groups range on 3830 and 3831.

**Row 105's leaf (item 4499, run1752, the ranges take of run1748's file).** State 1976, leaders range 129, record
1 (who=1), `who..ally_mask`, byte 4440: `reg_gatherers[1]` (`+0x1160`) ours 0, theirs 1. That is the only leaf
parting on 1976 or 1977. 1976 is who=1's first census sweep: theirs counts four region gatherers against
`gatherers` 3 (3 in region 11, 1 in region 1), and region 1 holds no peasant. One of who=1's citizens rides a sea
transport whose move ends in **sea region 65**. `Leader::plan_strategy`'s rider arm counts it with `incw
0x10de(%ebx,%esi,2)` at `6baa2f`, and the only test before that is the sign (`js` at `6baa29`). So
`reg_xport_peasants[65]` writes `0x10de + 130 = 0x1160`, which is the next `ushort[64]`'s second slot.
`Unit::think_civilian_transport@005f40d0` reads and writes the same array with no test either. This crate counted
the rider in its own slot for region 65, and the image drops a number past 63. It now lands the write where the
original's does (`Sim::xport_alias`, `docs/AI.md` §58). Row 105 is not whole: leaders 4,656 → 5,056, first 1976 →
3583, and the row's first parting 1976 → 2983 (units). The same alias moved four rows of the second battery on leaders:
row 10 3,976 → 5,801 (first 1576 → 3976), **row 30 3,748 → 4,548, whole**, row 110 4,995 → 5,995 (first 3176 →
5344), row 130 1,976 → 4,721 (first 1376 → 4573). The second battery's lines go 78 → 79, and the third's reach 89 % →
92 %. Nine East Indies pair packets have their leaders line whole (the `reg_gatherers` leaf they parted on), so
packets' lines go 899 → 908 on the merged tree. `row_105_s_rider_to_sea_region_65_lands_in_reg_gatherers_on_run1752_s_ranges` holds every leaders range on
1975 and 1976.

**Row 105's units leaf (item 4502, run1752).** State 2983, units range 655, record 17 (who=1's `1/17`),
`collide_frame..play` byte 38: `unit_masks2` ours 0, theirs 65536. On 2983 `1/17` turns from `TypeIndex` 0x163
to 0x165. `Unit::set_type@00612fa0:208`–`219`, like `Unit::init@00612100:253`–`264`, raises `unit_masks2 &
0x10000` on a type that `is(0x165, 1)` and clears it on any other, and a unit left holding the bit calls
`update_ceo_position` from nowhere to its own tile. This crate wrote neither the bit nor that call, and decided the
CEO by its type. Both now follow the original (`Sim::init_ceo_mask`; the set_type adapter's `is_ceo`), and the
crossing test reads the bit. Units go 2,983 → 3,359, first 2983 → 3359 (range 3707, record 127,
`myhits..launch_frames` byte 8, `inside_down` ours −1, theirs 128). That is the row's first parting too. Leaders
(3583) and groups (4355) do not move. `row_105_s_ceo_carries_the_ceo_bit_from_its_set_type_on_run1752_s_ranges` holds
every units range on 2982 and 2983.

**Row 105's Freighter (item 4511, run1752).** State 3359, units range 3707, record 127 (who=1's `1/127`),
`myhits..launch_frames` byte 8: `inside_down` ours −1, theirs 128. On 3359 who=1's Transport Freighter `1/135` (TI
322) is born and three German Infantry (TI 103) go aboard, `1/127`, `1/128`, `1/129`. `Object::insert_inside@
00647e90` appends at the bottom of the host's chain, so theirs links `1/135 → 1/127 → 1/128 → 1/129` by
`inside_down` and back by `inside_up`. This crate kept no chain for a unit host: the host named its last rider by
slot, and each rider named the host above and nothing below. It now keeps the order of entry (`Unit::boarded`,
`Sim::cargo_chain`; `docs/TRANSPORT.md` §6.5). Units go 3,359 → 5,235, whole. The row's first parting goes 3359 →
3583 (leaders); groups (4355) does not move. The same chain moves five rows of the other two batteries on units:
**row 40 2,487 → 4,974, whole** (the first battery 7 → 8 of 8); row 10 3,914 → 5,664 (first 1747 → 3771); row 30
2,334 → 4,114 (first 2334 → 3184); row 110 5,017 → 5,297 (first 2184 → 4492); row 130 3,034 → 4,422 (first 2354 →
3411). Packets' lines go 924 → 947 (28 rows, every one on units: 23 whole, 5 on fewer ranges).
`row_105_s_freighter_chains_its_riders_in_the_order_they_boarded_on_run1752_s_ranges` holds every units range on 3358
and 3359.

**Row 5's leaf (item 4507, run1753, the ammo take of run1743's file, `RNG_MASK=0x8u`).** State 4805, ammo range 1,
record 0 (slot 0), `rolling..start_roll_angle`: bytes 7 and 11, `launch.x, launch.y`, ours (4944, 30710), theirs
(4945, 30709), and bytes 41 and 84, the aim's `angle` and `dx`, which follow from the launch. It is the only parted
range; the stone beside it (slot 1) agrees. The round is who=1's Slinger `1/22` (type 82, piece 32), at (5064, 30744)
facing −1,097,334,784, loosing `CHAR_ATTACK2` at frame 22 on a building. Its socket is `launch::BAYS`' piece-32 row,
fitted from run17's twenty headings (`docs/COMBAT.md` §70.2). The original's own `get_position` on run1579's packet,
swept over all 361 whole degrees, says the three rows held 205, 324 and 345 of them, and this heading is one of the
misses. The rows are now the sweep's centroids, 361 of 361 each, and equal piece 384's (item 4277) to the digit. Row
5 is whole: **7 of 8, 93 of 96 lines, reach 95 %** as the third battery's moved column, on the tree merged with
4502. No other row of the three batteries moved; the third pair's window `1/22` on 5633 had pinned the same three
launch differences, and they close. `row_5_s_slinger_stone_leaves_from_the_original_s_socket_on_run1753_s_ranges` holds every ammo range on 4804
to 4806.

**Row 105 whole (item 4512, run1752).** *Leaders, 3583*: range 191, record 1, who=1's `oil_patches` `size` ours 10,
theirs 20. Both sides prune the list from twelve patches to ten (arm 4.2), length and elements agreeing;
`SimpleArray<int>::remove@00462e70` only shortens the length, so the capacity stays 20. The leader now keeps each
shrinking array's capacity (`Leader::oil_patches_size`, `mil_trainers_size`). Leaders 5,056 → 5,235, whole.
*Groups, 4355*: range 204, record 84 (who=1's slot 20), `num` ours 49, theirs 50. `think_scout` pushes `1/94`
(type 200, its `+0x80` naming slot 9) onto slot 22; `Groups::push_group@0070f9e0`'s second walk kills it from slot
9 alone, so slot 20 keeps listing it. This crate also swept every seat for the leaving squads (since item 465); the
sweep is gone (`docs/GROUPS.md` §30.3). Groups 5,217 → 5,235, whole, and **row 105 is whole**: the third battery 8
of 8 on the tree merged with 4507. The same fix closes golden chapter 41's three `group` rows (902, 968).
`row_105_s_pruned_oil_list_keeps_its_capacity_on_run1752_s_ranges` holds every leaders range on 3582 and 3583,
`row_105_s_pushed_unit_stays_listed_by_the_slot_it_left_on_run1752_s_ranges` every groups range on 4354 and 4355.

**At the pass of 2026-11-21** (DECISIONS 148 §2, §3). The three found columns read 0, 1 and 5 of 8 whole, 64, 65
and 90 of 96 lines, and 27, 53 and 88 % by reach. Every game of the twenty-four has an idle human. The fourth
battery is rows 15, 35, 55, 75, 95, 115, 135 and 155, named before any take (item 4510), taken when this one reads
7 of 8 now. Scored at the tip, row 105 parts three lines, each with its leaf on run1752's disk: units on 2983
(below), leaders on 3583 (below) and groups on 4355 (range 204, record 84, `num` ours 49, theirs 50). Row 10 parts
five, each on run1739's disk: units 1747 (`inside_down`), world 2365 (range 6920, record 3039, `block.present` ours
1, theirs 0), leaders 3976 (range 129, record 1, `who..ally_mask` byte 2488, ours 2, theirs 3), guys 4880 (range
1030, record 140, `last_angle` ours 610064529, theirs 555024384) and ammo 5178 (ours emits no line, theirs holds 3
ranges). Rows 40, 5, 130, 30 and 110 hold sums; each one's take keeps the lines it parts on (`0x1u`, `0x8u`,
`0x81u`, `0x801u`, `0x88bu`).

*Not established*: ~~row 5 names no leaf, since its take holds sums~~ (item 4507, above). ~~Row 105's next partings are units on 3359 (range
3707, record 127, `inside_down` ours −1, theirs 128; item 4502)~~ (whole, item 4511, above). ~~Row 105's next partings
are leaders on 3583 (range 191, record 1, `oil_patches` ours 10, theirs 20) and groups on 4355 (range 204, record 84,
`num` ours 49, theirs 50), both on run1752's disk.~~ (whole, item 4512, above.) `go_inside` and `come_out` still do not call
`update_ceo_position`. The alias is built for the rider arm and the transport's two accesses. The
kinds-8/0xe arm's unbounded write (`6bae11`) is still a seam here, and no capture has entered it.

## 12. Parity held out, fourth: eight more lobbies named before the original plays them (item 4510)

DECISIONS 148 §2, 2026-11-21. Rows 15, 35, 55, 75, 95, 115, 135 and 155 of the same order, declared in
`HELD_OUT_FOURTH` (`64617fe79`, 11:32 −05:00) before any file was recorded (the eight were written between 11:38
and 11:39), each recorded idle by the client's page to 6000 and played by the original as `run1760 + k` under the
checksum hook alone, with no ranges. Each is the human against one computer, as its lobby stands. The scores are
pinned once in `SCORES_FOURTH`, on `691ff3eba`'s tree; this found column is the estimate now: **5 of 8 whole, 90
of 96 lines, reach 91 %** (43,550 of 47,349 states), where the third read 5 of 8, 90 of 96 and 88 %, the second 1
of 8, 65 of 96 and 53 %, and the first 0 of 8, 64 of 96 and 27 %.

| row | run | lobby | states | whole | first partings (state) |
|---|---|---|---|---|---|
| 15 | run1760 | Southwest Mesa, difficulty 0 | 6,001 | **12** | whole |
| 35 | run1761 | Great Sahara, Classical | 6,001 | **12** | whole |
| 55 | run1762 | East Indies, Medieval | 6,001 | 10 → **12** | ~~units 4275~~ (item 4518), ~~groups 5576~~ (item 4531) |
| 75 | run1763 | Great Lakes, Gunpowder | 5,342, ended on 5341 | 11 | ammo 4004 |
| 95 | run1764 | East Indies, Information | 6,001 | 9 → **12** | ~~leaders 5266~~ (4519, §12.4), ~~units, guys 5909~~ (4524, 4536, §12.5) |
| 115 | run1765 | Southwest Mesa, difficulty 2 | 6,001 | **12** | whole |
| 135 | run1766 | Great Sahara, difficulty 2 | 6,001 | **12** | whole |
| 155 | run1767 | Great Sahara, difficulty 2 | 6,001 | **12** | whole |

The original refused no file. In row 75, the one game it ended itself, our walk holds no `game_over` by that tick
(`over: None`). `docs/RUNS.md` run1760 to run1767 holds every value, and the pins hold both sides of every first
parting.

*Not established*: ~~no row names a leaf, since each take holds sums only.~~ ~~Row 75 parts first by state (ammo on
4004, ours 3143699460, theirs 3217755213), then~~ (row 75 named and whole, item 4517, below) ~~row 55 parts first
(units on 4275, ours 1914015254, theirs 708677162), then~~ (row 55's units named and closed, item 4518, §12.1) ~~row 95 (leaders on 5266, ours 871988666, theirs 426802620)~~ (named and closed, item 4519, §12.4).
Each needs a ranges take of its file, keeping the lines it parts on (DECISIONS 148 §4), before its leaf can be named.

**Row 75's leaf (item 4517, run1768, the ammo take of run1763's file, `RNG_MASK=0x8u`).** State 4004, ammo range 1,
record 0 (slot 0), `rolling..start_roll_angle`: byte 7, `launch.x`, ours 3922, theirs 3923, and bytes 41, 83 and 84,
the aim's `angle` and `dx`, which follow from the launch. It is the game's first round: who=1's Crossbowmen `1/163`
(TI 172, land, piece 122) at (3960, 34440) facing −475,070,464, loosing `CHAR_ATTACK3` at frame 6 at the human's unit.
Its socket was item 3347's planar row in `launch::MEASURED`, one bolt off run982. The original's own `get_position`
on run1579's packet, swept over all 361 whole degrees for each of piece 122's three keys, admits one `launch::Bay`
region a key (133, 688 and 417 lattice points); the rows are their centroids, (11,399, 84,486), (14,863, 64,484) and
(15,287, 75,439), heights 166, 134 and 161, and they are piece 1178's rows (item 3712, the Asian style) over its scale
1.04 to the unit, an independent fit agreeing. run982's three bolts still land on their dump's points. Row 75 is
whole: **ammo 4,682 → 5,342, twelve lines to the original's end**, and the fourth battery's moved column reads 6 of 8.
`row_75_s_crossbow_bolt_leaves_from_the_original_s_socket_on_run1768_s_ranges` holds every ammo range on 4003 to
4013, and `data::launch::tests::the_original_s_release_agrees_at_every_heading_for_the_crossbowmen` the sweeps
(`RON_BAY_SWEEPS_4517`, outside git).

### 12.1 Row 55: a boat is born through `Unit::update_hits` (item 4518)

**How it was established.** run1769 is run1762's file again, with the ranges of units and groups kept to 6000
(`RNG_MASK=0x21u`, the scorer's line). Its sums are run1762's. On 4275 the units line grows from 6,052 ranges to
6,074 on both sides, and one range parts: **range 3947, record 142, `myhits..launch_frames` byte 0, `myhits`
(`+0x20`, the unit's max hit points): ours 172, theirs 192.** The unit is who=1's **Merchant Fleet `1/142`, `TI` 318**,
a sea unit, born on 4275. Its caster is the Armed Caravan `1/64` (TI 60): on 4274 it holds a cast order, and on 4275 it
is inside the fleet. Both caravans read 145/145 on both sides. Every other field of the fleet agrees, its damage
(`+0x24`) at 0 included.

**The direction: ours dropped a term.** Who=1 is tribe 22, the Dutch (`has_tribe_bonus(0x16)`).
`Unit::init@00612100:580` calls vslot `+0x15c`, which `Unit::vftable` names `Unit::update_hits@0060e930`, for every
unit `Objects::init_unit` makes. A boat is one of them. That function's Dutch arm (`0060eab4`..`0060eb98`) adds
`ages × DUTCH_HP_BONUS` to a merchant kind, a caravan (`UnitTypeData::is_caravan`, `unit_flags2 & 8`) or a supply
unit. Ours' ordinary birth took `Sim::unit_hits` (`units/store.rs`), which carries that arm. `transport_boat`
(`ai/transport.rs`) took the type's raw `HITS`, 172. It now takes `unit_hits`, and the fleet is 192.

**Diff-backed**: `row_55_s_dutch_merchant_fleet_is_born_with_its_update_hits_on_run1769_s_ranges` compares every
units range on 4274 and 4275, byte for byte, and names theirs' `1/142` by `TI` 318 and `myhits` 192.
**Moved**: units 5,833 → 6,001, whole; row 55 has eleven lines whole. ~~Groups part as found, on 5576: range 191,
record 83, `id..march` byte 8, `num` ours 42, theirs 43.~~ (closed, item 4531, §12.2)

*Not established*: which term of the arm the fleet enters by. Ours' fleet type carries `unit_flags2 & 8`, so it
enters as a caravan. This follows from ours' total, not from a read of theirs' predicate. No capture has a Marines
caster's boat born to a Dutch or Nubian owner, where `marines` re-runs `update_hits` after this birth.

### 12.2 Row 55: a group's list holds object numbers, so a reused number rejoins it (item 4531)

**How it was established.** On run1769's ranges, the groups line agrees through 5575 and parts on 5576 in one slot:
**range 191, record 83 (who=1's slot 19, army 5's group), `id..march` byte 8, `num`: ours 42, theirs 43.** Every other
field of the record agrees. The list differs by one entry: theirs keeps the short 44 at index 31, and ours dropped it.
The units line agrees on both states. `RON_DEBUG_UNIT=1/44` names the units. On 5575 no live `1/44` exists: the member
at index 31 is dead on both sides, and neither had pruned it. On 5576 **Elite Javelineers `1/44` (TI 84)** are born
into that number, at (35352, 41208), with no army.

**The direction: ours dropped a member theirs kept.** A probe's backtrace on 5576 (one env guard, two commits,
`6e0616103` and `1b2117753`, reverted whole in `a9b1ecf0d`) names ours' only prune: `build_train → come_out →
push_group → get_open_slot → get_num` on slot 83. The javelineers leave their building, and the open-slot search runs
`get_num` over who=1's slots. `Group::get_num@00714700`'s large arm (43 members, not under four) drops a member only
when `objects[who][short] +8 & 1` is clear. The list at `+0x8cc` is shorts, so on 5576 short 44 names the newborn, which
is active, and theirs keeps it. Ours' list held the dead occupant's slot in `Sim::units`, because a reused number takes
a new slot. So ours read the member as dead and dropped it.

**The build.** `Sim::add_unit` (`Unit::init`) now calls `seat_lists_take_the_number`. On a birth, every army's list and
every pool slot of the owner that still names a dead occupant of the new unit's number names the new unit instead.
`add_unit` already carries `path_recursion` and the chain words across a reused number the same way (§37.2 of
`docs/GROUPS.md`).

**Diff-backed**: `row_55_s_army_keeps_the_member_whose_number_a_newborn_took_on_run1769_s_ranges` compares every
groups range on 5575 and 5576, byte for byte. It names record 83's `num` 43 and short 44 at index 31, and ours' member
31: dead on 5575, the Elite Javelineers on 5576. **Mutation** (`tools/mutate.py`, the call removed): held, exit 101,
the one failed test that one, at range 191 on 5576. **Moved**: groups 5,989 → 6,001, whole; **row 55 has twelve lines
whole**, and the fourth battery is 7 of 8 whole.

*Not established*: the rebind covers the seated lists alone (army lists and pool slots). Other lists the original keeps
as shorts read the same way, but none is rebound here and no diff reaches them: a hotkey group, a building's garrison,
and a stack group's selection. Nothing has been read on what theirs' army 5 does with the javelineers after 5576. A
whole `normalize` would drop them, since their `+0x80` is not 83, but its first call on group 83 has not been located on
either side. Both sides' groups and units lines agree to 6000.

### 12.3 Parity held out, fifth: rows 3 to 143, three seats and a team (item 4527)

DECISIONS 149 §3, 150 §2 and §3, 2026-11-21. Rows 3, 23, 43, 63, 83, 103, 123 and 143 of the same order, each with
one seat and one team of two added, declared in `HELD_OUT_FIFTH` (`aece988eb`, 21:55 −05:00) before any file was
recorded (written 21:59 to 22:01). **The page sets both**: `Event::AddSeat` adds a computer
seat up to eight, `Event::Team` sets a seat's team from 0 to 8 (8 none), and the page's own rows make each by keys
(`docs/LOBBY.md` §2, §3). Teams 0 to 3 ally (`LeaderData::is_team`), and these rows' `TEAM_STYLE 1` locks them.

**Three seats, because the map holds three.** Every row is `MAP_SIZE 2`, which `rules.xml`'s `mapsizes` names
"Small (2/3-player)"; a fourth seat would move `MAP_SIZE` and leave the row's lobby. Each row keeps its human (seat 0,
tribe 4) and its computer (seat 1) and adds a computer of nation 0, 1, 2, 3, 5, 6, 7 or 8 (`HELD_OUT_FIFTH_SEATS`),
named by its nation's first leader. The team alternates: the human and the added computer are team 0 on rows 3, 43,
83 and 123, against the row's computer; the two computers are team 1 on rows 23, 63, 103 and 143, against the human.
The declaration's columns are the page's block after the row's own events and the additions, each through
`Choices::apply`.

**The recorder needed a widening.** No finished donor seats three on any of the eight lobbies, so none could be
written until `donor_serves` let a donor differ in `PLAYERS` (§8.2). Each file is `client --record <file> --headless
--page-of <capture> --seat <tribe> --team <a>=<t> --team <b>=<t> --frame 6000`; `--seat` and `--team` press the
page's keys after the capture's lobby (`Page::press`). `the_fifth_s_files_carry_the_declared_seats_and_team` reads
each file back against the declaration's rows.

Each was played by the original as `run1773 + k` under the checksum hook alone, with no ranges, between 22:05 and
23:07 −05:00, and pinned once in `SCORES_FIFTH` on `87ad488ce`'s tree. That
found column is the estimate: **1 of 8 whole, 30 of 96 lines, reach 48 %** (21,315 of 43,524 states), where the
fourth read 5 of 8, 90 of 96 and 91 % on two seats and no team. The original seated three and the team on every take.

| row | run | lobby | team | states | whole | lowest partings (state) |
|---|---|---|---|---|---|---|
| 3 | run1773 | Great Sahara, difficulty 3 | human + added | 6,001 | **12** | ~~3857, 4777, world 4990~~ whole (MAPGEN §35) |
| 23 | run1774 | Atlantic Sea Power | the computers | 6,001 | 10 | **leaders 0**, units 5695 |
| 43 | run1775 | Great Sahara, Ancient | human + added | 6,001 | **12** | ~~3192, 3223, 3299, 3442, 3833, 3899, 3995, 4341~~ whole |
| 63 | run1776 | East Indies, Enlightenment | the computers | 4,223, to 4222 | **12** | ~~1582, 1789, 3683, 3986~~ whole |
| 83 | run1777 | Great Lakes, Industrial | human + added | 6,001 | **12** | ~~4007, 4154, 4470, 4624, 4698, 5657, 5996~~ whole ([COMBAT §7.4](journal/2026-11-28-item-4784.md)) |
| 103 | run1778 | East Indies, Modern | the computers | 3,295, to 3294 | **12** | ~~1750, 1757, 1790, 2557 (GROUPS §3.4), ammo 2860, world 2983~~ whole (COLLISION §2) |
| 123 | run1779 | Great Lakes, Gunpowder | human + added | 6,001 | 3 | ~~builds, groups 2977~~ whole (below) |
| 143 | run1780 | Great Sahara, difficulty 1 | the computers | 6,001 | **12** | whole |

The original ended rows 63 and 103 itself, both with the two computers allied against the idle human; our walk
holds no `game_over` by either end (`over: None`). `docs/RUNS.md` run1773 to run1780 holds every value, and the
pins hold both sides of every first parting.

*Not established*: no row names a leaf, since each take holds sums only. Row 23 is whole (§12.6). Row 63 is whole: leaders 1582
(COSTS, 4542), units 1789 (ARMY, 4553), ammo 3683 (`launch.rs`, 4558), builds 3986 (AI §29.5, 4563). Later range takes and bookings are indexed in the queue.

**Row 123 whole (item 4546, run1785).** The leaf was who=1's producer 2000's `queued` on 2977, ours 3, theirs 2. who=2
left the one shared `find_counters[0x1c]` at 2011, who=1's count (its mark); `find_build@009e2970` resets such a
cursor to 2000 and starts at 2001, so who=1's three trainings on 2976 went 2007, 2000, 2007, where ours went 2000
first. The lap resets now (`ai_host::lap`, `find_unit`'s too; AI §11): twelve lines whole.

**Bays (4547, 4559).** 736 takes 1440's; 4559: eight (`launch::BAYS`, `pivot::RELEASES`; 1224 is 169's). 4561:
an unbuilt Village's close fixes borders. 4565: COMBAT §12.3; 4564: §43.2.

### 12.4 Row 95: a CEO going in leaves its city (item 4519)

**How it was established.** run1770 is run1764's file again, with the ranges of units, guys and leaders kept to 6000
(`RNG_MASK=0xc1u`, the scorer's line). Its sums are run1764's. On 5266 one leaders range parts: **range 128, record 1
(who=1), `flags` byte 3: ours `0x01`, theirs `0x03`**, so theirs' `leader_flags` holds `0x2000000`, the economy's dirty
bit (`docs/ECONOMY.md`, the rate's lazy period), and ours' does not. Every other leaders range agrees, and the units
and guys lines agree on 5265 and 5266. Theirs' trace on that frame has `Unit::do_cast` reaching
`Objects::init_unit`. In ours on the same frame, who=1's **CEO `1/19` (TI 357)**, which held a cast order (spell 650)
on 5265, is inside the newborn **Transport Freighter `1/184` (TI 322)**.

**The direction: ours skipped a call.** `Unit::go_inside@0061a2e0` opens, for a unit with the CEO bit (`+0x6c &
0x10000`), with `Unit::update_ceo_position@005f96b0(its tile, -1)`. That function `find_city_at`s the owner's city on
each side's tile centre and raises `0x2000000` when the two differ. The CEO stands in its city, and `-1` is no city,
so the bit rises. `come_out@00617c10:519`–`524` makes the mirror call after `set_new_location`, `(-1, the spot's
tile)`. Ours built the tile-crossing, `init` and `set_type` arms only.

**The build.** `Sim::board` and `Sim::go_inside` call `update_ceo_position(unit, its tile, None)` for each figure going
in. `land_passenger` and `come_out_place` call `(None, the spot's tile)` once the figure is placed.

**Diff-backed**: `row_95_s_ceo_dirties_its_economy_as_it_boards_its_freighter_on_run1770_s_ranges` compares every
leaders range on 5265 and 5266, byte for byte. It names record 1's dirty bit, clear on 5265 and set on 5266, and the CEO
`1/19` aboard on 5266 alone. **Mutation** (`tools/mutate.py`, `board`'s call removed): held, exit 101, failing that test
at range 128 on 5266 (`[3, 7, 130, 1, …]` against `[3, 7, 130, 3, …]`) and row 95's score pin. **Moved**: leaders
5,266 → 6,001, whole; **row 95 has ten lines whole**.

*Not established*: the `come_out` arm has no diff yet. It is built from the reading alone, at both of ours' exits. The
CEO does not leave the freighter before 6000 in ours, and no capture shows a CEO garrisoning a building. ~~Units and guys
part on 5909~~ (closed, §12.5).

### 12.5 Row 95: the MLRS bears from its pivot node (item 4536)

5909: record 99, the MLRS `1/99` (TI 273, piece 223), `turret_angles[0]` ours 687 << 16, theirs 680 << 16.
`pivot::NODES` lacked `(223, 4)`; built off run883b, diff-backed by
`row_95_s_mlrs_bears_from_its_pivot_node_on_run1770_s_ranges`. Story: its journal.

### 12.6 Row 23: setup claims under the colonized limit (item 4534)

`analyze_map` sets the player-region bit after every `build_empire` (`Setup::build_game@005ac190:881`), so who=0's
setup pass gives (16, 42) to no one: run1781's `oil_patches` `[2, 5]`. `docs/journal/2026-11-22-item-4534.md`.
Units whole (item 4538): Copper's `update_hits` arm, `docs/COMBAT.md` §4.3.

## 13. Parity held out, sixth: rows 13 to 153, three seats, a team and a scripted human, to 12,000 (item 4566)

DECISIONS 151 §6, 152 §4, 2026-11-22. Rows 13, 33, 53, 73, 93, 113, 133 and 153 of the order `Start:` counts, by the
fifth's recipe (§12.3): each keeps its human (seat 0, tribe 4) and its computer (seat 1, tribe 11, 8, 2, 11, 12, 11,
17, 6) and adds a computer of nation 9, 10, 13, 14, 15, 16, 18 or 19, none already seated and none the fifth added
(`HELD_OUT_SIXTH_SEATS`). The team alternates as the fifth's: the human and the added computer are team 0 on rows 13,
53, 93 and 133; the two computers are team 1 on rows 33, 73, 113 and 153. Two things are new. **Each game closes on
12,000**, twice the five before (`SIXTH_FRAMES`). **And the human plays from a script.**

**The minting serves a held-out lobby.** `recgame::minted_packages` (§9.1) takes any list of orders; only the
script's objects are one lobby's. So `diff::held_out::script_rule` reads §9's three orders off a row's own built start:

- **the move**: slot 0's unit `0`, sent 2,400 units along the first of four headings (toward the map's centre on x,
  on y, then away on x, on y) whose point is on the map and in the unit's own region (`tregion_alt`);
- **the train**: slot 0's building `2000` queues one Citizen (TI 50), available to slot 0;
- **the Farm**: the Farm available, the Citizen's and the Farm's prices together inside slot 0's stock, dropped on
  the tile centre nearest the capital within 12 tiles that `blocked_site` calls clear (ties by y, then x), and built
  by slot 0's Citizen nearest the drop point (ties by object number).

Frames 30, 60 and 90, and every field (`queued` 2, `orders` 1, `form`/`width` −1), are §9.1's
(`scripted_orders`). **On run53's lobby the rule gives §9's script package for package**
(`the_script_rule_gives_run53_s_lobby_the_minted_script`). A row the rule refused would be recorded idle; none was.
Unit `0` is a land unit on every row: Scout (TI 69) on 13, 53 and 153; Explorer (71) on 33 and 113; Commando (73) on
73; Special Forces (75) on 93; Elite Special Forces (77) on 133.

**The declaration is `dcaf33581`** (17:20 −05:00): `HELD_OUT_SIXTH` (the page's block per row, as §12.3's) and
`HELD_OUT_SIXTH_HUMANS` (each row's objects and points), held by
`the_sixth_held_out_eight_are_the_rows_the_rule_names_seated_and_scripted`, which builds each row's start from the
page and runs the rule. It went red with row 113's Farm point bent by one. No file existed before it.

**The files.** The client recorded each row idle to frame 1 (`client --record <draft> --headless --page-of <capture>
--seat <tribe> --team <a>=<t> --team <b>=<t> --frame 1`), so the header, donor and frame-0 package are the client's,
as the fifth's. `the_sixth_s_files_are_minted` builds the start from each draft's header, checks it gives the
declared human, and mints the packages again with the three orders, closing on 12,000:
`item4566-row<RRR>-12000.rcx`. `the_sixth_s_files_carry_the_declared_seats_team_and_orders` reads them back.
Playback (`checksum::playback`) applies the orders to our walk through `Stream::pump` (§9.2), as it does every
recording's packages.

Each was played by the original as `run1788 + k` under the checksum hook alone, between 17:31 and 18:51 −05:00, and
pinned once in `SCORES_SIXTH`. That found column is the estimate: **1 of 8 whole, 20 of 96 lines, reach 49 %**
(32,565 of 66,044 states); **inside the first 6,001 states, 59 %** (24,891 of 41,960), against the fifth's 48 %.

| row | run | lobby | team | states | whole | lowest parting (state) | reach in the first 6,001 |
|---|---|---|---|---|---|---|---|
| 13 | run1788 | Amazon | human + added | 12,001 | 2 | units, builds, groups, guys 7675 | 6,001 of 6,001 |
| 33 | run1789 | Great Sahara, Enlightenment | the computers | 3,944, ended on 3943 | 1 | units, cities 2411 | 2,411 of 3,944 |
| 53 | run1790 | East Indies, Classical | human + added | 12,001 | 1 | units, guys 3358 | 3,358 of 6,001 |
| 73 | run1791 | Great Sahara, Industrial | the computers | 3,438, ended on 3437 | 1 | units, cities 1563 | 1,563 of 3,438 |
| 93 | run1792 | Great Lakes, Modern | human + added | 12,001 | 1 | units 2342 | 2,342 of 6,001 |
| 113 | run1793 | Great Lakes, Gunpowder | the computers | 4,573, ended on 4572 | 1 | units, guys, cities 2259 | 2,259 of 4,573 |
| 133 | run1794 | Great Sahara, all techs | human + added | 6,085, ended on 6084 | 1 | leaders 956, builds 958; leaders 1757 (4575); units, builds and leaders 1905 (4585); **units 1906** (4594) | 956 of 6,001; 1,906 now |
| 153 | run1795 | Great Lakes, difficulty 2 | the computers | 12,001 | **12** | whole | 6,001 of 6,001 |

The original ended rows 33, 73 and 113, each with the two computers allied against the human, and row 133. Our walk
holds `game_over` from ~~10112~~ 9522 (item 4577) on row 93 and from 4118 on row 113, and none by the others' ends. Walls agree on every
state of all eight. `docs/RUNS.md` run1788 to run1795 holds every value; the pins hold both sides of every first
parting.

**Read against the sample** (152 §5). Row 153 runs whole to 12,000 under a script, and row 13 to 7675, past every
earlier battery's end. The other six part before 3400, as idle rows did, so the found column alone does not say
the sample's trouble is what a person's own orders reach: one row whole and one long reach are not a battery's
verdict.

**Row 133's first leaf, the battery's first** (item 4575; run1797, the file's ranges take, `docs/RUNS.md`). On 956
who=2, the added computer, rebuilds its make list; theirs' `make_list[3]` is a Jet Fighter (TI 295) ×10 at `val` 986,484,
no escrow, and ours' an ICBM (TI 316) ×1 at 2,000,000 with an escrow; on 958 theirs queues the four Jet Fighters at
`2/2011` and ours the ICBM at `2/2017`. **Theirs refused the nuke**: who=2's one enemy, who=1, has the Missile Shield
queued at `1/2005` (both sides, byte for byte), and `create_units`' nuke arm skips an enemy researching it
(`docs/AI.md` §158). Every line but walls moved; the row's first parting is leaders on 1757 (range 308, record 2,
`make_list[2]`: `t`'s low byte ours 0xba, theirs 0x11; `val` ours 6,749,936, theirs 6,477,032; `escrow` 1 and 0; `num` 1
and 3; `cat` 8 and 6).

**Row 133's second leaf** (item 4585; run1797's ranges, no take). Decoded whole, 1757's slot 2 is ours' Bunker (TI 442,
build record 28) at 6,750,000 with an escrow in who=2's capital. Theirs' is TI 273 at 6,478,056; ours carries that entry
in slot 3. Ours listed the Bunker again in slot 8 (`cat` 8), where theirs has the Market (TI 436) at 5,610,000 in its
second city. Ours computes that Market too. **Theirs never listed the Bunker.** The capital's `city_flags` are `0x405b`
on both sides. Bit `0x8` (`ever_attacked`) spares the tower arm's halving (`docs/AI.md` §167), so the Bunker is worth
13,500,000, and `check_income`'s 32-bit product (256 × that) wraps negative. Every line but walls moved again, and the
row's first parting is units, builds and leaders on 1905.

**Row 133's third leaf** (item 4594; run1797's ranges, no take). On 1905 the units, builds and leaders lines part on
one unit. Who=2's Citizen `2/72` (TI 0x32) holds ours' `MOVE_TO` and `GATHER` of its Oil Well `2/2008` against theirs'
one `REPAIR` of the capital `2/2000` (units range 3966). `2/2008`'s `gather_down` is 72 against −1 (builds range 2061).
Who=2's `flags` byte 3 is 0x00 against 0x02 (leaders range 265), the dirty bit a killed `GATHER` raises. **Theirs
acted**: the capital carries damage 5,949, past half its hits. On frame 1904 (`(1904 + 2000) & 63 == 0`)
`Build::process`'s repair recruit sends it the nearest not-busy citizen (`docs/AI.md` §167). The arm is built. The
row's first parting moves one state, to units alone on 1906. Builds go to 2166 and leaders to 2212.

*Diff-backed*: every number above (the hook's twelve sums on every state), and row 133's leaf on
955 to 958 (every leaders range), and its third on 1904 and 1905 (every units, builds and leaders range). *Read, not diffed*:
that `script_rule`'s choices are what a person would make; only their effect on the original is compared. *Not
established*: no other row names a leaf, since each take holds sums only, but row 73. Item 4576 read it off run1798's
ranges: on 1563, who=2's Caravan `2/31` is homed on its ally who=1's city 3, and ours links its trade order. Item 4583
built why theirs does not (run1800's packet, `docs/CARAVAN.md` §4): `do_trade`'s link gate refuses a home that is not
the caravan owner's without `has_preq(BASE_BONUSTYPES)`, and `LAB_005eda11` gives the order again. That moved rows 73
(first parting 1563 → 2779), 33 (whole but ammo, first 3386) and 113 (whole but cities, first 3995). ~~none of the three
new partings is read.~~ Row 73's 2779 is read and built by item 4589 (`docs/ANIM.md` §16): who=2's ARMOREDCAR `2/70`,
idled by its guard stand, is put back on `CHAR_ATTACKWALK` by `Guy::move`'s moving walk; row 73 is whole but ammo,
~~first 3279, unread~~ first 3279, read and built by item 4595 (`docs/COMBAT.md` §24.4): who=2's Armored Car `2/32`,
on `CHAR_ATTACKWALK` at the gone Citizen `0/4`, releases on 3278 into `Objects::add_ammo`, which counts `graph_index`
1008 while `Ammo::init` refuses the round; **row 73 is whole on all twelve lines, 3,438 of 3,438**. Row 33's 3386 is named and closed by item 4591, below. ~~Row 113's 3995 is not read.~~ Row 113's 3995 is read and built by item 4592 (§13.4). Also not established: a script past §9's three orders, or one issued after frame 90; whether row
13's 7675 and the sample's 7055 are one mechanism.

**Row 93's first leaf: the President heals** (item 4577, run1799). run1799 is row 93's
file to 12,000 with the checksum and ranges hooks (`RNG_MASK=0xffbu`). On state 2342, units range 1359 (record 39,
who=1) parts on `healing` alone: ours 0, theirs 20. The unit is who=1's Volksgrenadiers `1/39` (TI 109, land, a
captain), walking under an `AttackTo` and guarding who=1's President `1/17` (TI 355, about 600 away). Its figure
`1/40` parts in the same set: `damage` ours 1, theirs 0; `damage_frac` ours 8, theirs 6. Both sides took the frame's
blow (+6), and theirs had taken the point off first. `(39 + 2341) % 20 == 0` is the 20-frame phase of
`process_healing@005e0670`'s three economic-patriot arms. The President's arm (`:179`–`:203`) heals on an allied cell
or one nobody owns. This crate carried it as a SEAM in `units/heal.rs` (parked 3686a). The Antipater/Wellington arm
(`ANTIPATER_HEAL_RATE` 20) was ruled out: no unit of TI 361 or 368 exists on 2340 to 2342. The arm is built as
`Sim::president_heal`, between the Senator's and the CEO's. **Units 2,342 → 2,686.** The row's first parting is now
2686, where units, builds and guys part on one state (units range 1145, record 31, `flags` ours 17, theirs −111).
Ammo goes 3,924 → 4,263. Deaths (3,464 → 3,406), items (4,832 → 3,127) and goods (4,140 → 3,056; first parting
3157 → 3056) lose agreeing states, all past 2686.

*Diff-backed*: the arm on allied ground, by every units range on 2341 to 2343
(`row_93_s_volksgrenadiers_heal_beside_their_president_on_run1799_s_ranges`). *Read, not diffed*: the unowned-cell
half (`iVar8 < 0 ||`, `005e0670:184`); `1/39` stood on allied ground, so only the unit test holds it.

**Row 33 whole: the Musketeer's socket** (item 4591, run1801, the ammo take of run1789's file, `RNG_MASK=0x8u`). State
3386, ammo range 4, record 4, `rolling..start_roll_angle`: byte 7, `launch.x`, ours 6906, theirs 6907, and bytes 19 and
41, which follow from the launch; `launch.y` 32948 agrees. It is the only parted range. The round is who=2's Musketeers
`2/25` (TI 99, land, piece 49) at (6840, 33096) facing 244,973,568, loosing `CHAR_ATTACK3` at frame 4 on 3385. Piece
49's rows were item 3691's fit to the disk's 92 rounds, each a feasible region's centre-most point. The original's own
`get_position`, after `init_position`, on run1579's packet, swept over all 361 whole degrees for each of the three keys,
admits one `launch::Bay` region a key (411, 196 and 113 lattice points); the fitted rows held 357, 361 and 329 of the
headings, and this one is a miss of the third. The rows are now the regions' centroids, (33,049, 139,808), (11,451,
166,599) and (12,330, 162,102), heights 218, 176 and 178. They are piece 1105's rows to the digit (item 3692, the
Asian-style Musketeer, fitted from run1361's packet), an independent fit agreeing. **Ammo 3,927 → 3,944: row 33 is
whole on twelve lines to the original's end 3,943**, the sixth's second whole row (2 of 8). No other row of the sixth
moved. `row_33_s_musket_ball_leaves_from_the_original_s_socket_on_run1801_s_ranges` holds every ammo range on 3385 to
3400, and `data::launch::tests::the_original_s_release_agrees_at_every_heading_for_the_musketeers` the sweeps
(`RON_BAY_SWEEPS_4591`, outside git). *Diff-backed*: the round's launch on 3386 and the row's twelve sums on every
state. *Read, not diffed*: the `CHAR_ATTACK1` row's four headings the old fit missed; no capture has a round on one.

**Where a row's landing writes** (DECISIONS 154 §6). Each open row has a heading below. A landing writes under its own
row's heading and touches nothing above this paragraph (four updates and two merges conflicted there). The table
above is the found column and is not edited again; `SCORES_SIXTH` and the queue's line hold what stands now.

### 13.1 Row 13

Whole by 4616 (parted on 7675). run1788 holds sums (item 4579).

### 13.2 Row 53

→ 3713 by 4660 → … → 6751 by 4836 → 10758 by 4842 → 11773 by 4846 → whole by 4848 (COLLISION §3.3, §27; AI §259.1, §138.7; COMBAT §17.8, §39.4, §22.7, §46.1; MOVEMENT, the crew).

### 13.3 Row 93

2686 → 2965 by 4590 → … → 10819 by 4843 (units, guys, world) → 11158 by 4847 (units, builds, ammo, guys, leaders) → 11454 by 4854 (units) → 11501 by 4858 (leaders; ATTRITION) → 11712 by 4861 (AI §188) → whole by 4869 (LEADERS §13.2; ORDERS §6.9.2; COMBAT §96, §59.2, §95, §94, §93, §92, §68.1, §47.2; COLLISION §25.1, §5.5, §4.3; AI §75.4, §368.1; CITIES §9.3; CHECKSUM §16, §23.9; GROUPS §6.8, §6.9).

### 13.4 Row 113

**Whole: 12 of 12 lines, 4,573 of 4,573 states, to the original's end** (item 4592, run1802). Cities parted on
3995 with the sums' low halves equal and high halves 8 apart: the same bytes in another order. run1802's cities range
11, record 0, `vans[k]`, byte 4 (`who`) reads ours 1, theirs 2. who=1's city 0 holds `(3,2) (3,1)` on theirs, where
ours walked `(3,1) (3,2)`: who=1's Caravan `1/34` (TI 59, land) links on 3995, after who=2's `2/131` (TI 59, land).

**A city's `vans` stand in the order the links were made.** `ArrayBase<CaravanLink>::add@0046e550` appends, its one caller
`do_trade`. `Array<CaravanLink>::remove@0046e4e0` keeps the rest in order, its one caller
`end_trade_route`. Ours stamps a link when `do_trade` makes it (`Caravan::linked_at`), and `Sim::city_links` walks by the
stamp, which also closes run1325c's packet (cities 2 ranges → 0). Held by
`row_113_s_city_walks_its_caravan_links_in_the_order_they_were_made_on_run1802_s_ranges` and
`cities_tests::a_city_s_caravan_links_stand_in_the_order_they_were_made`. Not established: a link `end_trade_route`
leaves standing because its end has closed (theirs keeps it; ours drops it).

### 13.5 Row 133

Whole to 6,084 by 4857. run1797, *diff-backed*.

**Items 4597 to 4620**: units → 2376, builds → 2432, ammo → 2408, leaders → 2413, cities → 2448 (GROUPS, COMBAT
§84, a Temple's close, two walks by `o`).

**Items 4628, 4632**: units → 2440 → 2543 (run1819's packet, `get_damage`'s rocky step; `fight`'s emplaced latch).

**Items 4691 to 4857**: units → 3628 → … → whole, leaders → 5603 → 5758 → whole (`FILTER_COMBAT`, ARMY §13, MERCHANT
§2.2; air refusal, COMBAT §66.8; Bribe, §90, §91; `local_20`, ORDERS §34.6; scorch, COMBAT §42.1; `z`, §46.1;
pivots, §55.3; wonder clock, AI §69.7; COSTS; COMBAT §60.7; siege retarget, ARMY §18; Marble; its reset; Angkor).

## 14. Parity held out, seventh: rows 8 to 148, the human ordering through the game, to 12,000 (item 4600)

DECISIONS 154 §7, 2026-11-23. Rows 8, 28, 48, 68, 88, 108, 128 and 148 of the order `Start:` counts, by the sixth's
recipe (§13): each keeps its human (seat 0, tribe 4) and its computer (seat 1, tribe 8, 13, 16, 11, 17, 5, 13, 3) and
adds a computer of nation 20, 21, 22, 23, 11, 17 or 0, none already seated on its row (`HELD_OUT_SEVENTH_SEATS`); 20
to 23 had never been added by a battery. **Row 108 adds no seat**: its own lobby already holds three (Greek and
Egyptian computers at seats 1 and 2), the most `MAP_SIZE 2` holds, so it takes the team alone (`NO_SEAT`). The team
alternates as the sixth's: the human and the added computer are team 0 on rows 8, 48, 88 and 128; the two computers
are team 1 on rows 28, 68, 108 and 148. Each game closes on 12,000 (`SEVENTH_FRAMES`).

**The one change: the human keeps ordering.** `ordering_rule` is §13's `script_rule` and a square. After §9's three
orders, on every 600th frame from 600 to 11,400 (nineteen rounds) one package carries two orders, as one turn of a
person's input does: the capital `2000` grouped and one Citizen queued (`queue_up`, num 1), then unit `0` grouped and
moved in §9.1's fields (`orders` 1, `queued` 2, `form`/`width` −1). Round `r` moves unit `0` 2,400 units along heading
`(i + r) % 4` from where round `r − 1` sent it, `i` being the heading §9's move took. So four moves close a square,
and the last corner is the first move's point. The points are named from the built start and not walked: a unit or a
capital gone by its round, or a corner the unit cannot reach, is part of the test. On all eight rows `i` is 0 (toward
the centre on x), and every corner is on the map and in unit `0`'s region. Unit `0` is a Scout (TI 69) on rows 8, 48,
68, 108, 128 and 148, Special Forces (75) on row 28 and an Explorer (71) on row 88: land units every one.
`the_ordering_rule_is_the_script_and_a_closed_square_on_run53_s_start` holds the rule on run53's lobby. There the
first three orders are §9's script, package for package.

**The declaration is `f7d2e41c6`** (11:16:48 −05:00): `HELD_OUT_SEVENTH` and `HELD_OUT_SEVENTH_HUMANS`, held by
`the_seventh_held_out_eight_are_the_rows_the_rule_names_seated_and_ordering`. It went red with row 8's first corner
bent by one. No file existed before it.

**The files and takes.** The drafts and the minting are the sixth's (`the_seventh_s_files_are_minted`,
`item4600-row<RRR>-12000.rcx`; `RON_RECGAME_DIR` names the donors' directory). Row 8 was minted and played alone first
as run1804: **the original took it** to 12,000 with no relaunch. The other seven were then minted and chained, one at
a time. Rows 128 and 148 waited for the disk (59 GB, under 60) and item 4611 took them (§14.6).

As found, pinned once in `SCORES_SEVENTH`: **1 of 8 whole, 6 taken, 20 of 72 lines, reach 59 %** (of the six's
states); **inside the first 6,001 states, 87 %**, against the sixth's 59 % as found.

| row | run | lobby | team | states | whole | lowest parting (state) | the last round before it | reach in the first 6,001 |
|---|---|---|---|---|---|---|---|---|
| 8 | run1804 | Great Sahara, difficulty 3 | human + added | 12,001 | 2 | units 9896 | 16, on 9600 | 6,001 of 6,001 |
| 28 | run1805 | East Indies, Modern | the computers | 4,248, ended on 4247 | 2 | units, builds, guys, world 3956 | 6, on 3600 | 3,956 of 4,248 |
| 48 | run1806 | Great Sahara, Classical | human + added | 12,001 | 1 | ammo 5607 | 9, on 5400 | 5,607 of 6,001 |
| 68 | run1807 | East Indies, Classical | the computers | 3,949, ended on 3948 | **12** | whole | — | 3,949 of 3,949 |
| 88 | run1808 | East Indies, Medieval | human + added | 12,001 | 1 | units, deaths, guys, leaders, world 2741 | 4, on 2400 | 2,741 of 6,001 |
| 108 | run1809 | Great Sahara, Classical, melee | the computers | 12,001 | 2 | units, builds, groups, guys 7421 | 12, on 7200 | 6,001 of 6,001 |
| 128 | run1810 | Great Lakes, difficulty 2 | human + added | 12,001 | 11 | leaders 3338 | 5, on 3000 | 3,338 of 6,001 |
| 148 | run1811 | Great Sahara, difficulty 4 | the computers | 12,001 | 1 | units 10879 | 18, on 10800 | 6,001 of 6,001 |

The original ended rows 28 and 68, each with the two computers allied against the human. Walls agree on every state
of all six, and items on rows 8, 28 and 68. `docs/RUNS.md` run1804 to run1809 holds every value, and the pins
hold both sides of every first parting.

**Read against the sixth.** Every lowest parting is past round 4, so the ordering human agrees through at least four
of its rounds on every row, and through sixteen on row 8. *Diff-backed*: the hook's twelve sums on every state, ours
against theirs. *Read, not diffed*: whether a parting is the ordering's own work or a computer's. Each take holds sums
only, and no row's leaf is named. The column "the last round before it" is a frame count and not a cause.

**Where a row's landing writes** (DECISIONS 154 §6). A landing writes under its own row's heading below and touches
nothing above it. The table is the found column and is not edited again.

### 14.1 Row 8

Open: units part on 9896, round 16's move on 9600 the last order before it. run1804 holds sums.

### 14.2 Row 28

Open: units, builds, guys and world part on 3956; the original ends the game on 4247. run1805 holds sums; run1813
holds units, builds, guys and world ranges to the end.

**Item 4613, the first leaf** (the seventh's; it joins `held_out::SPENT`). On 3956 units range 5, `0/0` (Special
Forces, TI 75) `targeted` ours 5, theirs 6; builds range 7, `0/2000` `targeted` 0 against 1. *Diff-backed*
(`row_28_s_bazookas_drop_their_chase_of_a_citizen_on_run1813_s_ranges`): who=1's Bazookas `1/35` and `1/52` chase
Citizen `0/7` on both sides through 3955, every range agreeing there; on 3955 theirs ends both walks and retargets
both, ours keeps them. The review and `do_move`'s dead-target arm are ruled out (`docs/journal/2026-11-23-item-4613.md`).

**Item 4619, the arm, and the row moves: 3956 → 4027.** *Read on a packet* (run1816, `RON_STATE_FRAME=3955`): a third
member of group 66, `1/25`, finds `0/0` in `Unit::think_attack` and hands it to `Group::target_opportunity`; each member
takes `Unit::target_opportunity`'s yield and re-searches. Ours refused the yield in `attack_action_yields` on the mask
`0x840002` alone; the original refuses only when the held target is siege and the attacker neither siege nor a
building (`005fffc0:150`–`:166`), and a shielded unit holding a building takes the range tests (`600440`). Both arms
are built. *Diff-backed* (the row 28 test, extended): on 3956, ours before | theirs, `1/35` `path.length` 11 | 0,
`unit_masks2` 0 | 16; `1/52` `flags` 17 | `0x91`, `path.length` 8 | 7; `0/0` `targeted` 5 | 6; all agree now.
`SCORES_SEVENTH[1].moved` 2 → 7 lines whole; the lowest parting ammo 4027 (`docs/journal/2026-11-23-item-4619.md`).

**Item 4626, the India Bazooka's bay: 4027 → 4167.** run1820 is row 28's file to 4028 with the ammo ranges. On 4027
ammo range 1, record 1 is who=2's `2/34`, a Bazooka (TI 139, land), firing at `0/2000` on 4026 under `CHAR_ATTACK2`
frame 7 from **piece 1849** (base 89 at art style 5), which `BAYS` lacked. run1816's packet holds its three
`AttachPos` rows; `fit_bay.py` fits each, 361 of 361 headings. *Diff-backed*
(`row_28_s_round_at_the_capital_on_run1820_s_ranges`), ours before | theirs: `launch` (12264, 12552) | (12208,
12465), `sz` 145 | 296, `total_time` 12 | 11. 7 → 9 lines whole (`docs/journal/2026-11-23-item-4626.md`).

**Item 4630, the India Infantry's bay, and the row is whole.** run1821 is row 28's file to 4168 with the ammo ranges.
On 4167 ammo range 1, record 0 is who=2's `2/50`, an Infantry (TI 102, land) on **piece 1812** (base 52 at art style
5), firing at `0/2000` on 4166 under `CHAR_ATTACK2` frame 4; `BAYS` had no row for it. run1816's packet holds its six
`AttachPos` rows, and `fit_bay.py` fits each to piece 52's regions exactly. *Diff-backed*
(`row_28_s_round_on_run1821_s_ranges`), ours before | theirs: `launch` (13032, 9000) | (12973, 9025), `sz` 24 | 144.
`SCORES_SEVENTH[1].moved`: 9 → 12 lines whole, 4,248 of 4,248 on every line.

### 14.3 Row 48

Whole, 12,001 states (4824; older: 4820, 4815, 4806, 4802, 4794, 4791, 4615, 4759).

### 14.4 Row 88

Whole (item 4882). run1846 is the row's whole take, every line but walls to 12,000; run1808
holds sums. Stories: journals.

**Item 4614**, diff-backed by run1815's ranges:

- **The seam's fix** (DECISIONS 155 §9). `Object::kill_contents@00645550` calls `Unit::come_out(p, 0)` and then
  `Unit::die_uber(p, 0)` on each head of `inside_down`; this crate let each rider die aboard. `kill_contents` now runs
  `Sim::rider_come_out` (the boat's ring for the captain, the captain's for each member) and kills the squad in
  `die_uber`'s order, the captain last; a rider whose `come_out` refuses dies aboard through `close_inside_disc`. On
  2740 who=2's Peltasts `2/38`..`2/40` (TI 84) come ashore off the sunk barge `2/71` (TI 320) and die there. Off,
  world parts on 2741 (`block.present` ours 0, theirs 1).
- **A fire raft dies with its shot.** On 2741 theirs' deaths slot 0 is who=1's Heavy Fire Raft `1/87` (TI 335); ours
  kept it alive. `Unit::fight@005fd4d0:900`–`906`: after `fire_ammo`, a type whose `unit_flags` carries `0x2000`
  (`uflags::SELF_DESTRUCT`) takes `Object::die(this, 3, −1, 0)`. Built in `fight_as`'s ranged arm, held by
  `combat::fight::tests::a_fire_raft_dies_with_its_shot`.

**Item 4622: a self-destructing shooter splashes from the shot's middle.** `Ammo::do_damage@00678060` at `678652`
calls the shooter's vslot `+0x18` (on `Unit`, `return 1`) and at `678675` tests its type's `unit_flags & 0x2000`; with
both, `678681`..`6786a0` set the splash centre to `((sx + ex) / 2, (sy + ey) / 2)`, truncated, which the cell walk and
both arms' distances read. Barge `2/61`'s `myhits..` on 2741 read ours 12, theirs 0. Built in `Sim::land`.

**Item 4625: the Carrack fires from its starboard battery.** Ammo record 0 on 2791 is who=1's Carrack `1/82` (TI 342,
piece 292) firing `CHAR_ATTACK2`'s node 1 at `2/61` on 2790: `sx, sy, sz` ours (16824, 11640, 0), theirs (16866,
11729, 35). **Ours acted**: `launch_point` had no row for piece 292. Its nine `RELEASEEVENT`s are swept on run1579's
packet and fitted, built as nine `BAYS` rows, held by `data::launch::tests::the_carrack_s_round_leaves_its_starboard_battery`. run1818 agrees to 2792 on all twelve.

**Item 4631: a transport's kill plunders as its cargo.** On 2883 who=1's `encrypt` reads `bucket[1]` (timber) ours
15,500, theirs 15,485, and `bucket[2]` (wealth) ours 17,667, theirs 17,767. On 2882 the Carrack's round sinks `2/61`
carrying who=2's Despot `2/24` (TI 0x160), with who=1's Despot `1/14` 2,115 away (reach 2,304). **Ours acted**: it asked the barge whether it was a hero, and
paid the Despot's 15 in the least-stocked good. `Object::take_damage@00652020` at `653090` tests the victim type's
`+0x2b4 & 0x10` and at `6530a5`..`6530a9` takes `inside_down_who` and `inside_down`, so the ally test and the
GENERAL/CARA/SUPPLYWAGON `is` tests read the cargo's head. An empty transport (`js 0x6533b2` at `6530ba`) skips the
plunder and the Inca refund. `plunder` redirects the same way, so `GENERAL_PLUNDER` 100 beats the 15 and is paid in
wealth. Built as `Sim::plunder_victim`, held by `cities_tests::a_transport_s_kill_plunders_as_its_cargo`.

**Item 4633: a boat's damage comes ashore on its squad's tail.** On 2902 units range 3709 reads `damage` ours 12, theirs 0,
on who=2's Elite Javelineers captain `2/29` (TI 84), and theirs' 12 is on the tail `2/31`. On 2901 the barge `2/65` (TI
320, 44 of 50) unloads them. `Unit::same_damage@005f9400` walks the receiving squad from its last live figure up `o_up`,
owing the larger damage fraction of `myhits` less the squad's `total_damage@00609c00`: 30/256 of 110 is 12, on the tail.
Built in `Sim::same_damage` (`docs/TRANSPORT.md` §6.4), held by
`ai::transport::tests::a_boat_s_damage_comes_ashore_on_its_squad_s_tail`.

The score, `SCORES_SEVENTH[4].moved` (12,001 states; columns in each comment). The first parting:
2741 → 2791 (4622) → 2883 (4625) → 2902 (4631) → 2985 (4633) → 3028 (4662) → 3033 (4664) → 3069 (4668) → 3095 (4674)
→ 3112 (4676) → 3441 (4680) → 3574 (4683) → 3717 (4689) → 4166 (4693) → 4363 (4743) → 4384 (4746).

**Item 4662: a stale attack is cleared, not retargeted.** On 2984 who=1's Trebuchet `1/61` (TI 266) ends its
attack-ground; the Attack under it names `2/63` at uid 93, a number another barge holds. `Unit::work@0060d180:300`–`:340`
marks the object at `(whom, ox)` in danger and, on the uid mismatch, writes `ox`/`whom` −1 and returns; `fight` searches on
2985. On 2985 `order.target` ours (64, 2, 94) → (−1, −1, 93), theirs (−1, −1, 93). Held by
`orders::reused_target_tests::an_attack_on_a_reused_number_is_cleared_and_searches_a_frame_later`.

**Item 4664: a ship fires from the water** (`Object::fire_ammo@0064c8b0:166`, `z` + 100): on 3028 raft `1/94`'s
round `sz` −173 → 100.

**Item 4668: `check_hit` takes the last of a tie** (`docs/COMBAT.md` §9.4): on 3033 `1/83`'s `damage` 3 → 7.

**Item 4674: `set_all_pivots` bears on `objects[whom][ox]`**: on 3069 `1/46`'s `cavarch_o` −1 → 61.

**Item 4676: `remove_group@006f8b50` writes only `army` −1** (`docs/ARMY.md` §3.3): on 3095 slot 130's `army` ours
0 → −1, `stamp` 741 → 1523.

**Item 4680: `Ammo::inc_time` holds a shooter on `flags & 1` alone** (`67d3c4`): on 3112 the boarded `1/72`'s
`hold_frames` 0.

**Item 4683: a unit off the map is fired at** (`Ammo::init:178`): on 3441 `2/111`'s round at `1/0`, theirs slot 4.

**Item 4689: a raft sunk in its work repaints** (`Guy::process`, frame 64): on 3574 `1/139`'s 9×9 bits 1.

**Item 4693: a rider dying aboard heads its cell** (`remove_from_inside`): on 3717 Market `2/2041`'s `up_who` −1 → 2.

**Item 4743: `check_hit` writes a round's pair** (`:42`–`44`): on 4166 slot 15's `whom, ox` (2, 137) → (−1, −1).

**Item 4746: a push onto an emptied army's slot is its record**: on 4363 record 139's `order_num` 6 → 7.

**Item 4756: a tower's limit reads `FORTGARRISON2..4`**: on 4568 `2/38` seats in `2/2014` (limit 7).

**Not established.** `Unit::resolve_unit_collision@005f9d30:79`'s suicide arm is not built: no capture has been shown
to reach it. A building shooter always splashes from the landing (`Build` and `Wall` fill vslot `+0x18` with a
`return 0`). The Carrack's node-2 `CHAR_ATTACK2` row (frame 24) is one unit off at heading 283; piece 128's six
node-0 attack keys still fall back to the figure's square on row 88 after 2883. A transport's head rider is its
lowest live slot, not `inside_down`'s ring head (no capture kills a mixed cargo); so does `eject_riders` (4633a). `do_damage`'s puncture on a
`check_hit` finding the shooter is unbuilt (4743a).

### 14.5 Row 108

Whole, row 13 too: the probe marks the Farm seen (item 4616's journal).

### 14.6 Rows 128 and 148

Taken by item 4611 (run1810, run1811, sums). Both whole to 12,000, 12,001 of 12,001 on every line.

**Row 128** (item 4635, run1828): on 3338 leaders range 1, record 0, `reg_terr[1]` ours 198, theirs 0.
`Leader::gain_tech@006dcb60:1305`–`:1322` fixes the borders for a temple or fort border prerequisite, a Civic epoch,
or an age under tribe bonus 0xd, the table moved or not. *Diff-backed*
(`row_128_s_russian_age_fixes_the_borders_on_run1828_s_ranges`).

**Row 148** (item 4618's bays, then item 4637, run1836): on 10879 units range 28, record 1 (the Citizen `0/1`),
`unit_masks` ours 12, theirs 16396. `take_damage@00652020`'s `0x6529da` marks the victim's captain `0x4000` on a hit
by an Aztec Barracks, Stable or Dock unit. *Diff-backed* (`row_148_s_aztec_slayer_marks_its_victim_on_run1836_s_ranges`);
its clear and its disband pay rest on the reading. Journals: items 4618, 4635, 4637.

## 15. The states round a leaf, and a row's pin (the pass of 2026-11-27)

DECISIONS 160 §3. The
scorer names one range a line, the first that parts. `print_ranges` prints
every range that differs over a window of states, against a take that keeps
ranges:

```sh
zsh tools/check.sh probe print_ranges /path/to/install GAME.rcx /path/to/run/map-14 4006 4007
zsh tools/check.sh probe print_ranges /path/to/install GAME.rcx /path/to/run/map-14 4007 4007 --rec ammo:3
```

`probe` runs the built example on one slot of the host's budget (DECISIONS
181 §3; `zsh tools/check.sh build --release -p rondata --examples` builds
it, and a binary older than a source is refused). The walk ticks only to
`HI`: what happens on the tick *from* state N is read with `HI` at N + 1
or more (item 5154). `RON_DEBUG_*` prints nothing here; those are the solve
walk's, through `tools/adler_solve.py` (items 5136, 5139).

Each line is a state, a checksum line, ours' range and record, and the fields
that differ with both values, or the bytes where no decoder names them; a
units range is followed by its unit's slot, type and place. A range one side
holds alone is said as that side's. `--rec LINE:RECORD` prints one record's
every field on both sides on each state of the window, parted or not, and
`--all` every field of each parted range. Its last line counts the ranges
that differ, and it exits 0 on none, 1 on some, 2 on an error. A line the
record's mask did not keep is said once. An ammo sprite's 99 bytes are named
by the sim's own table of what it writes (`sim::checksum::AMMO_WORDS`), here
and in the scorer's leaf. It replaces the probe test each row landing
cherry-picked from the one before and reverted before its gate.

**A row's `moved` score** is written by `tools/repin_held.py <log> --row N
--write` from the line the score test prints under `--nocapture`; the
sentence above the literal stays the landing's to write.

## 16. What a donor lends, classed (item 4798, 2026-11-28)

~~The window's `--record` (`crates/client/src/recording.rs`, `Recording::open`)
takes its header from `from_lobby` (§8.2) with the first finished `.rcx`
under `--logs` that `donor_serves` accepts.~~ It takes no donor since item
4834 (§16.8). What the donor lends is §8.2's
"borrowed" column; everything else is computed from the page's choices or
chosen. The frame-0 `leader_options` is not lent: the window passes its own
(`Input::leader_options`).

**Classed across the recordings on disk**
(`what_a_donor_lends_is_classed_across_the_recordings_on_disk`): 48 finished
with a rules section, the bottle's 47 (two of its 49 are cut, §8.1) and the
2017 sample. A field is *constant* when it takes one value over all 48, *a
function of the choices* when one version and one set of option bytes fix
it, *neither* otherwise.

| field | wire bytes | values | class | from the install today |
| --- | --- | --- | --- | --- |
| Game, GameInfo and player markers | 3 | 1 (`16 42 50`) | constant | **yes** (§16.1, item 4800) |
| `Game` +0x554..+0x6e4 run state | 400 | 1 | constant | **yes** (§16.1) |
| semaphore (`bits` and mask) | 4 + 32 | 1 | constant | **yes** (§16.1) |
| rules marker | 1 | 1 (`92`) | constant | **yes** (§16.1) |
| Types stretch | 500,334 | 2 | a function of `STARTING_TECHNOLOGY` (option 16): 3 at 3, 45 at 0 | **yes**, per lobby (§16.2–§16.7) |
| `Constants` +0x00..+0xd40 (and its 4-byte re-walk) | 3,396 | 1 | constant | **yes** (§16.1) |
| combat table, 493 × 493 | 486,098 | 1 | constant | **yes, 243,049 of 243,049 cells** (`Loaded::table`) |
| 24 tribes with their markers | 34,392 | 1 | constant | **yes** (§16.1) |

**No field is neither.** The 2017 build lends the same bytes as the 2024
one in every field: they come from data both builds load. The combat table
is the install's composition (`docs/COMBAT.md` §5), seen red with one cell
bent.

**What the build costs.** The install builds every lent byte (item 4830:
1,024,660 of 1,024,660, §16.1–§16.7). The Types stretch is 49 % of the
section: 806 records, one per class's own `walk_rules_data`, with no class
discriminator on the wire (§4.2 step 2).

`rules.dat` at the install root is an earlier type set's rules section,
written without names: marker `92`, `TypeIndex` words 193 lower (`0x15f`
for `0x220`), out of sync at byte 0x2dfb. A scratch probe, nothing pinned.

**Not established**: whether the original plays a file whose rules section
is ours and wrong. Playback trusts the embedded tables, not the XML (§4.2),
so a wrong byte is expected to part the game, not to refuse the file. The
original has never been given one.

### 16.1 The small classes from the install (item 4800, 2026-11-28)

`rondata::rules_section` builds every lent class but Types from the user's
install, and `the_rules_bytes_from_the_install_are_counted` compares each
with every finished recording on disk, byte for byte. A class counts whole
or not at all. **`rules bytes from the install`: 524,326 of 1,024,660
lent** (`RULES_FROM_INSTALL`; the denominator is the rules section's
1,024,221 plus the 439 engine bytes outside it). Every built class equals
48 of 48 recordings. ~~Only the Types stretch is left (500,334).~~ None is (§16.7).

How each class is built. Nothing is copied from a recording, and no layout
is typed in: `rondata::pdb` reads `rise.pdb`'s TPI stream at run time
(MSF, `LF_STRUCTURE`, `LF_FIELDLIST`, `LF_MEMBER`, `LF_ARRAY`).

- **`Constants`** (3,396): every member of +0x00..+0xd40 from `rules.xml`
  (the tag is the field upper-cased, plus `dump::ALIASES`), at the scale
  `Constants::init@00569a90` loads it with. Most fields are plain
  `get_item` (the written integer, or a rational's numerator), and the
  arrays are plain `convert_int` of each `entryN`. `rules_section::LOADS`
  lists the 45 that are not: 11 `get_fraction(…, 0xc0)`, 24 at 0x100 plus
  `scholar_rate`'s per-entry `String::fraction(…, 0x100)`, five at 100,
  `unit_block_radius` ×0x30, `caravan_attack_bonus` ×10,
  `americans_marine_entrench` = `v − v/15 + 2` (5 written, 7 held), and
  `aztec_move_speed`, which nothing writes (only `Unit::update_speed`
  reads it), so it keeps the global's zero. Six tags the file lacks take
  `get_item`'s −1. Then the 4-byte re-walk of +0x804.
- **The 24 tribes** (34,392): `Tribes::init@006ef430` per the listing
  (0x6ef838..0x6ef8b0): `UNIT_CONTINENT` at +0x68, `BUILD_CONTINENT`
  +0x64, `BACKUP_BUILD_CONTINENT` +0x60 (the nation file's leading
  integer; `Install::tribe_defs`), `barbarian` 0, `tribe` the index,
  `people` a third of it. Then `graft[352]` from `UnitType::init`'s passes
  (`load::tribe_grafts`, already diffed against run3's `DUMP_ALL`). The
  decompile prints the three continent stores at one mangled offset, so
  the listing settles them. `set_barbarian` and `set_substitute_tribe`
  are Conquer the World's only.
- **The markers** (4, and the tribe marker inside the tribes):
  `SaveGame::walk_test@0043d840` writes the low byte of the section
  string's case-insensitive hash (`String::generate_hash@00a1b6b0`), and
  the hash multiplies by the executable's 50-entry `primes` table
  (`rise.pdb` `S_LDATA32` `0002:324864`, VA 0xb14500). The strings are
  "Game", "GameInfo", "Player", "Game Rules" and "Tribe rules", which
  give `16 42 50 92 8f`. The case-sensitive half reproduces the `hash`
  that `internal_strings.xml` writes beside each one
  (`the_marker_strings_hash_as_internal_strings_says`), so the table and
  the walk are the program's. The walkers' internal-string offsets do not
  follow the file's element order; the strings are named by the hash.
- **`Game` +0x554..+0x6e4** (400): named whole by the PDB, `frame_to_break`
  through `armageddon`. They hold `Game::clear@005950b0`'s state:
  `frame_to_break` −1 and every other field zero.
- **The semaphore** (36): `Game::Game@00435d20` sets `bits` 0x100 and
  zeroes the 32 bytes. `Game::run@00584590` sets bit 3 (recording) just
  before `RecordGame::init_record`.

**Diff-backed**: all seven classes, against every finished recording on
disk. The scales, the continents' offsets and the engine bytes' state
each rest on one reading, and the diff confirms each one.

**Not established**: a missing `get_fraction` tag (none today) and an array
shorter than its field (none today) refuse the build rather than guess.
`Install::tribe_defs` gives 0 for a continent its file lacks, where
`get_text_num` gives −1. No file in the install lacks one. ~~The take, a
window recording with no donor, waits on no class (§16.7).~~ Taken (§16.8).

### 16.2 The Types stretch by index, and the bonuses (item 4807, 2026-11-28)

**The class is the index.** `Types::walk_rules_data@00669800` walks
`types.list` from 0 to 0x325, and `Types::init@00669cc0` fills each class
into one fixed range, checking the count against its XML first:

| `TypeIndex` | class | records | wire bytes | walker |
| --- | --- | --- | --- | --- |
| `0x000..0x032` | goods | 50 | 16,692 | `GoodType` |
| `0x032..0x19e` | units | 364 | 398,434 | `UnitType` |
| `0x19e..0x21f` | builds | 129 | 43,799 | `BuildType` |
| `0x21f` | the item | 1 | 272 | `ObjectType` |
| `0x220..0x275` | techs | 85 | 20,773 | `TechType` |
| `0x275..0x2ac` | spells | 55 | 8,896 | `SpellType` |
| `0x2ac..0x326` | bonuses | 122 | 11,468 | `Type` |

`rules_section::type_spans` walks each index with its class's grammar
(§4.2 step 2). On every finished recording on disk, the 806 records end
exactly at the stretch's end (`the_types_stretch_walks_by_index`). The
spans are the same on both `STARTING_TECHNOLOGY` values, and only the
units differ between them: 274 of the 364 unit records take two values
(§16.7).
Every other class is one value over all 48 recordings. The walk counts
each class whole (`TYPE_CLASS_BYTES`).

**The head.** Every record opens with `TypeData` +0x04..+0x5e (`type`
through `grid_y`), and then the walked String is +0x74, `display_name`.
`rules_section::TypeHead` lays the head out from the PDB's `TypeData` at
`Type::Type@00663010`'s defaults: `tribe_mask`, `preq[3]`, `from`,
`where`, `upgrade` and `jump` all −1, `obs` and both `show` −2, everything
else zero.

**The bonuses** (11,468, 48 of 48). `BonusType::init@00670280` reads
`rules.xml`'s `TECHBONUSES` in order. It sets `type` to the index, and
`preq[0]` to the `PREQ` element's `preq0` through `Types::tech_key@00669610`.
`preq[1]` becomes the index less one for the six government bonuses
(`DESPOTISM_2`/`_3`, `REPUBLIC_2`/`_3`, `MONARCHY_2`, `DEMOCRACY_2`). It
also sets `desc`, which the walk does not write, so `display_name` stays
empty. `tech_key` matches a tech's `NAME` in `techrules.xml` order from
0x220. Then come its two keys, `none` (`TYPE_NONE`, −1) and `disable`
(`TYPE_ANY_BUILDING`, −2). Every comparison is `_wcsicmp`
(`String::operator==@00a1cbb0`), and `rules.xml` writes `None`. Seen red:
with `disable` at −1, 0 of 48 recordings are equal, the first parting at
+0x31c, ours `0xff` and theirs `0xfe`.

**The spells**: the recipe first read here is §16.3's, where the diff
settled it, and `rules_section::spells` documents it field by field.

**Diff-backed**: the index map (every recording's walk ends exactly at the
stretch's end), and the bonuses' bytes. The internal-string offsets the
loader reads its tags by are not mapped to tag names (4800a); the tags are
named by order and by value.

### 16.3 The spells and the item (item 4811, 2026-11-28)

**`rules bytes from the install`: 535,794 → 544,962 of 1,024,660**
(`RULES_FROM_INSTALL`). The 55 spells (8,896 bytes) and the item (272) are
each equal on 48 of 48 finished recordings. ~~Left in the Types stretch:
goods, units, builds and techs, 479,698 bytes.~~ None is (§16.7).

**The spells** (`rules_section::spells`, whose doc is the recipe) follow
`SpellType::init@00674a80` over `craftrules.xml`, with three points the
first reading left open, each settled by the diff:

- **`Type::load_cost` is not `Cost::parse`.** After a segment's leading
  integer, `t` is slot 1, `g` 2, `k` 3, `m` 4, `o` 5, and *any other
  letter is slot 0*. A zero amount is skipped, and the six slots are
  zeroed only when the text is non-empty. `craftrules.xml`'s `w`, `s`
  and `c` amounts are therefore food. `load::load_cost` reads it
  that way. `Cost::parse` refuses those letters, so `load::cost_slots`
  reads each such field as free (4811a). Seen red: with the unnamed
  letters skipped, 0 of 48, the first at +0xac, ours `0x00` and theirs
  `0x14`.
- **A building caster's `where` is the building itself** (the listing's
  `is_build_type` arm stores `from`). Only `Small City` is one. Seen red:
  with −1 there, 0 of 48, +0xb0a ours `ff ff ff ff` and theirs
  `9e 01 00 00`. A unit caster's is the unit's own pass-1 `WHERE`, through
  `build_key` (`Loaded::unit_where`).
- **`display_name` is `NAME`** for all 55.

`FROM` and `FROM2` go through `object_key`: `unit_key`, then `build_key`.
Each matches the `type_name` (`TYPENAME`, else `NAME`) case-insensitively,
then takes `none` −1 and `disable` −2 (`load::unit_key`, `load::build_key`).
The tail is laid out from the PDB's `SpellTypeData` by member name.

**The item** (`rules_section::item`). `ItemType::init@00677bc0` writes
`type` and, through `Type::set_name`, the name, which is `itemrules.xml`'s
one `ITEM`, `Goody Box`. It writes nothing else the walk reaches. So the
record is `Type::Type`'s head, then `ObjectType::ObjectType@0065f880`'s
`obj_masks..=age`, then two empty `SimpleArray<u16>`. The listing's stores
(0x65f8d3..0x65fa3b) set −1 at `hits`, `armor`, `domain`, `x_spacing`,
`y_spacing`, `abil`, `graft`, `special_upgrade`, both words of `support`,
and `age`, and zero everywhere else (`OBJECT_MINUS_ONE`). The decompile
prints the constructor's members as `_padding_`, so the listing settles
them. Seen red: with `support_cost` at −1 too, 0 of 48, +0xfc ours `0xff`
and theirs `0x00`.


**Diff-backed**: the spells' and the item's bytes, on 48 of 48.
**Not established**: the decompile prints `unit_key`'s loop bound as
`0x192`, not `0x19e`. No spell names one of the twelve units in between,
so the diff cannot tell, and the listing was not read.

### 16.4 The techs (items 4816 and 4821, 2026-11-28)

**Equal on 48 of 48, `ai[11]` included** (item 4821): `ai` parts on 0 of 85
techs (`the_techs_part_only_on_ai`, `TECHS_AI_PARTED` 85 → 0), so the class
counts whole and **`rules bytes from the install` moves 544,962 → 565,735 of
1,024,660** (+20,773). Item 4816 built everything but `ai`.
`rules_section::techs` follows `Types::init@00669cc0`'s writers:
`TechType::init@0066c7b0` over `techrules.xml` (it zeroes `ai` and
`leader_off`; `display_name` is `NAME`); then `alternatenames.xml`'s 28
`EPOCHTYPE`s, in file order, give techs `0x227..0x243` their eight `STRING`s;
then `TechType::set_research@0066cba0` sets `where` to `WHERE` by `build_key`
and `cat` to 3, or for an epoch tech its line `(index − 0x227) / 7` mapped
0, 1, 2, 3 → 3, 2, 1, 0. Seen red: with `cat` 3 on line 1, 0 of 48, techs +3826
ours 3 and theirs 2. `leader_off`'s only other writer is
`TechType::set_disabled`, reached from scenarios alone.

**Built (item 4821)**:
`ai` is `Loaded::tree`'s, from the loader's
`sim::ai::ai_load::compute_ai_values` (`docs/AI.md` §2.14), on
`Setup::STANDARD`. Seen red: `0x227`'s `ai[10]` +1 parts 1 of 85. The PDB's
field names are in the item's journal. **Diff-backed**: every byte.

### 16.5 The goods (item 4825, 2026-11-29)

**Equal on 48 of 48: `rules bytes from the install` 565,735 → 582,427**
(+16,692). `rules_section::goods`: `GoodType::GoodType@0066ff80` zeroes the
tail over §16.3's object defaults, and `GoodType::init@0066ea20` reads
`resourcerules.xml` twice (the fields, by tag, in the item's journal). The
tail is `GoodTypeData` +0x2b4..+0x2f8, named by the PDB. A basic resource's
rates are `String::fraction(…, 0x100)`. `largest_gather` is
`Lands::init`'s, on goods 0..6 alone: `sim::world::largest_gather`'s 1
there, 0 on the rares. Seen red: 0 there parts 0 of 48, tail +0x38 ours 0
theirs 1. **Diff-backed**: every byte.

### 16.6 The builds (item 4826, 2026-11-29)

**Equal on 48 of 48: `rules bytes from the install` 582,427 → 626,226**
(+43,799). `rules_section::builds` reads `buildingrules.xml` through
`BuildType::init@00632340`'s two passes (the fields by tag are in the
item's journal), over §16.3's object defaults. The tail is `BuildTypeData`
+0x2b4..+0x2e5, named by the PDB. Unlike the goods, the two lists are
`ObjectType::init_is_list@00661dd0`'s: `is_list` holds the building and
its `FROM` chain, ascending, and `is_strict_list` the building alone.
Each walks as count, capacity (equal to the count), grow step 1, flags
0, then the entries. `age` is `Types::finalize_grafting@00669840`'s
`get_age_slow`. `build_flags` is the loader's word. Seen red: the lists
empty, every record short (`0x19e` 323 bytes, theirs 341); `age` −1, 129
of 129 records part (+0x278 ours −1, theirs 0). **Diff-backed**: every byte.

### 16.7 The units (item 4830, 2026-11-29)

**Equal on 48 of 48: `rules bytes from the install` 626,226 → 1,024,660 of
1,024,660** (+398,434). `rules_section::units` is the recipe:
`UnitType::init@0061ab50`'s passes, the loader's derived words, and
`ObjectTypeData::is_slow@00661ae0` for the lists.

**The two values are the lobby's.** `Types::finalize_grafting@00669840`
runs after the lobby and caches `military_level` (+0x2dc) through
`get_preq(1, −1)`, which reads `STARTING_TECHNOLOGY`: the only word of the
274 records that parts (`the_units_take_their_lobby`: `0x41` 2 in the full
game, 0 at start 3), so the class is built per lobby (`setup_of`). Seen
red: one build for all, 3 of 48 part.

**`display_name` is `Type::lookup_display_name@006677f0`'s**: the `UNITS`
`STRING` of `typenames.xml` whose `hash` is the name's case-sensitive hash.
`Arqimmortal`'s is the second `Arquebus Immortal`'s. Red with `NAME`:
`0xa5` is 12 bytes short, 0 of 48. **Diff-backed**: every byte.
**Not established**: `tribe_mask` under "No Unique Units" (none on disk).

## 16.8 The window's header with no donor (item 4834, 2026-11-29)

`Recording::open` reads no `.rcx`. `recgame::from_install` lays
`rules_section::lent_from_install`'s classes where `from_lobby` copies a
donor's, in the lobby `setup_from` reads off the block. **`window headers
from the install`: 12 of 12** lobbies a finished recording serves, of the
161 on disk (`WINDOW_HEADERS`): every byte `recgame::write` gives equals
the donor-built header, in both lobby builds on disk (start 0 and 3).
Seen red: one tribe byte bent, 0 of 12, +0xf1d9a ours 1 theirs 0. The
window's `window-short.rcx` rebuilds byte for byte with no donor (59,249
bytes). **Diff-backed**: the 12 headers.

**Not established**: whether the original plays such a file in a lobby no
recording serves. In the harness lobby it has: item 4362's
`window-short.rcx`, replayed to 427 (`docs/RUNS.md`), is these bytes. A
lobby whose `Setup` no recording carries (start 1, 2 or 4+, an earlier
end, "No Unique Units") has its units unproven (§16.7).

## 17. Parity held out, eighth: rows 18 to 158, one order kind a round, to 12,000 (item 4886)

DECISIONS 155 §2, 166 §4, 167 §2, §6, 2026-11-30. Rows 18, 38, 58, 78, 98, 118, 138 and 158 of the order `Start:`
counts, the seventh's rows shifted by ten, with the seventh's seats, team and length (§14): each keeps its human
(seat 0, tribe 4) and its computer (seat 1, tribe 11, 16, 3, 17, 7, 11, 8, 18) and adds a computer of a nation not
already seated on its row (`HELD_OUT_EIGHTH_SEATS`): the seventh's 20, 21, 22, 23, 11, then 17, 17 and 0. **Row 118
takes tribe 17** where the seventh's sixth row took no seat: its own lobby holds two seats, not three. The team
alternates as the seventh's: the human and the added computer are team 0 on rows 18, 58, 98 and 138; the two
computers are team 1 on rows 38, 78, 118 and 158. Each game closes on 12,000 (`EIGHTH_FRAMES`).

**The one change: each round adds an order kind.** `kinded_rule` is §14's `ordering_rule` and the start's objects
the kinds name, read off the built start and not walked. After round `r`'s package (frame `600 r`, the capital's
Citizen and unit `0`'s move) comes `KINDS[r − 1]` on `600 r + 2` (a second package on `+ 4`; the pause's three share
one frame, as every recorded pause's do). The kinds are `ORDERS_LINE`'s whole files (§9.5, 24 of 27) in the line's
order, each the order its file added to step 4, in its fields: right-pressed's `gather` (`crew[0]` to the camp
`0/2001`), boxed (the whole crew to the Farm's point, `form` 9, `width` 50), attacked and followed (unit `0` on slot
1's unit `0`), gathered (the capital's rally on the Farm's point), chatted (every seat), paused (pause, the rally on
§9's move point, unpause), marketed (sell food, buy timber), city-gathered (the Farm's type), unqueued (the
capital's slot 0, its start `uid`), repeated (a group of no objects and unit `0`'s move again), renamed, hotkeyed
(the capital, key 1), garrisoned (the crew's last into the capital), buildmasked (the capital's infinite queue),
stanced (the capital), toggled (`ai off`, on 10,202), disbanded (`crew[0]`) and auto-explored (unit `0`). The crew is
slot 0's live Citizens on the start by number, §9's builder left out. **Left out, and said**: clicked and
clicked-main-view (the rounds carry their orders), rallied and picked (an earlier kind's order), came-out (its `uid`
is the walk's on the frame it is sent, not the start's) and right-pressed's `swarm_around` (its Farm site is placed
by §9's build and is no object of the start). Nineteen kinds remain, one a round. Nothing is filtered at play: a
Citizen, camp or capital gone by its round is part of the test, as §14's corners are. Unit `0` is a Scout (TI 69) on
rows 18, 38, 118, 138 and 158, an Explorer (71) on 58 and 78 and Special Forces (75) on 98; slot 1's unit `0` is its
own scout on every row. `the_kinded_rule_adds_one_kind_a_round_on_run53_s_start` holds the rule on run53's lobby.

**The declaration is `0dc3aaa98`**: `HELD_OUT_EIGHTH`, `HELD_OUT_EIGHTH_SEATS` and `HELD_OUT_EIGHTH_HUMANS`, held by
`the_eighth_held_out_eight_are_the_rows_the_rule_names_seated_and_kinded`. It went red with row 18's crew bent by
one. No `item4886-*` file existed before it.

**The files and takes.** The drafts are the client's (`client --record <draft> --headless --page-of <capture> --seat
<tribe> --team <a>=<t> --team <b>=<t> --frame 1`), minted by `the_eighth_s_files_are_minted` as
`item4886-row<RRR>-12000.rcx`. Row 18 was minted and played alone first as run1901, after the client's photograph
(the commander's word): **the original took it** to 12,000 and it came whole. The seven were then minted and run
by one chain, each waited on with `waitrun.sh`. Runs 1902 and 1903 played on the pool's lane 2 and the rest on lane
1. Lane 2 has staged another lobby's `GAMEINFO` for another lane (parked 4903a), so every take's logged lobby was
read against its row's declaration: all eight are the declared `GAMEINFO` and tribes, key for key.

As found, pinned once in `SCORES_EIGHTH`: **3 of 8 whole, 8 taken, 42 of 96 lines, reach 72 %** (53,881 of 74,686
states); **inside the first 6,001 states, 84 %** (37,647 of 44,686), against the seventh's 59 % and 87 % as found.

| row | run | lobby | team | states | whole | lowest parting (state) | the last round before it | the solve |
|---|---|---|---|---|---|---|---|---|
| 18 | run1901 | Australian Outback, difficulty 0 | human + added | 12,001 | **12** | whole | — | — |
| 38 | run1902 | East Indies, Ancient | the computers | 4,771, ended on 4770 | 1 | units, guys, world 3181 | 5, on 3000 (followed) | nothing unique |
| 58 | run1903 | Great Sahara, Medieval | human + added | 12,001 | 1 | builds, leaders, world 4177 | 6, on 3600 (chatted) | builds: ours' record `1/2040` dropped |
| 78 | run1904 | Great Lakes, Enlightenment | the computers | 4,277, ended on 4276 | 1 | units, groups, guys, leaders, cities 3601 | 6, on 3600 (chatted) | nothing |
| 98 | run1905 | Great Lakes, Modern | human + added | 12,001 | 1 | ammo 3052 | 5, on 3000 (followed) | nothing |
| 118 | run1906 | `MAP_STYLE` 18, difficulty 0 | the computers | 12,001 | **12** | whole | — | — |
| 138 | run1907 | Great Lakes, difficulty 4 | human + added | 12,001 | 2 | units, groups, guys, world 10235 | 17, on 10200 (toggled) | nothing unique |
| 158 | run1908 | Great Sahara, difficulty 3 | the computers | 5,633, ended on 5632 | **12** | whole | — | — |

The original ended rows 38, 78 and 158 early, each a row whose two computers share a team. Walls agree on every
state of all eight, and items on rows 18, 118, 138 and 158. `docs/RUNS.md` run1901 to run1908 holds every value, and
the pins hold both sides of every first parting.

**The solve** (`tools/adler_solve.py <file> <run directory> <line> <state>`, §17's freeing of it; DECISIONS 167
§6), on each open row's first parting, its lines alone or joined:

- **Row 58, builds on 4177: theirs' sum is ours with record `(2040, 0)` dropped**, an exact fit of both 16-bit
  halves. The record is slot 1's building `1/2040`, type 444 (`who..y_internal` opens on 1; `founder` 1, `flags`
  19, `queue_size` 20). Ours holds it on state 4177 and theirs' line does not. That is the row's first leaf: a
  building ours has one state or more before theirs, or one theirs has already closed.
- **Rows 78 and 98** fit nothing on any parted line. Row 98's ammo trades four records for four (ours' 0, 4, 5, 7
  against the state before's 1, 2, 3, 6), so the projectiles themselves differ.
- **Rows 38 and 138** fit only ambiguously: many two-byte fits and no joint placement, and on row 38 the units and
  guys lines part with different `Δa`, more than one change. Row 38's guys has one one-byte fit (record 65, `guy[143]`
  0 → 169), and it is a candidate, not a leaf.

So by 167 §6 the four rows the solve names nothing on each ask for one ranges take, and row 58 asks for none.

**Read against the seventh.** Three rows came whole as found, against the seventh's one. Every lowest parting is past
round 4: the human agrees with a new order kind each round through at least five of them on every row, and on row
138 through seventeen. Row 78 parts on 3601, the state after round 6's own package (the Citizen and the move). *Diff-backed*: the hook's twelve sums on every state, ours against theirs. *Read, not diffed*:
whether a parting is a kind's own work. The column "the last round before it" is a frame count, not a cause. Nor was
it read, on either side, whether each kind took effect: two sides that both ignored an order agree.

**Where a row's landing writes** (DECISIONS 154 §6). A landing writes under its own row's heading below and touches
nothing above it. The table is the found column and is not edited again.

### 17.1 Row 38

**The first leaf, 3181 (item 4918; run1918, the row's ranges to its last state 4770).** Slot 0's Citizen `0/19` (TI 50),
born on 3181 out of the capital `0/2000` (10080, 10848), its gather point (11232, 10848) on the Farm `0/2007`: the
same `angle`, move and `los` on both sides, but **ours set it down at (11016, 10920) and theirs at (10920, 11304)**,
so `dest_angle` parted (ours 1153564672, theirs 655687680). *Diff-backed*: the ranges on 3181.

**Item 4921: the unit arm follows the building arm.** *The direction*: theirs acted where ours did not. Run1920's
packet at logger frame 3180 (`step4.py`; the sweeps' table is 4921's journal): `come_out` on `0/19` takes the
building arm's re-seat (`619360`, to (11016, 10776)), then **the unit arm's**: `619ac2`'s `find_unit_with_radius`
finds `0/1` on the point, and `619be7` re-seats it to **(11064, 10872)**. The lone arm's sweep (`619f6d`) counts it
there under `FILTER_ALL`, refuses (11016, 10920) and takes (10920, 11304).

*The rule*: `come_out:1441`, after the building arm: a trainee with no attack (`+0x1e8` zero), or an armed one whose
building is not an enemy's, goes to `LAB_00619aa7`, where the unit search runs while the routing is still open
(`[esp+0x20]`). Ours ran it only with no building at the point. *The build*: `gather_route_last` runs it after the
building arm whenever the routing is open; killer
`a_point_on_a_building_with_a_unit_on_it_re_seats_on_the_bearing_to_the_unit`, its mutation held. *The value diff*:
on 3181 units record 19's `x`, `y` and `dest_angle` are theirs' (every units, guys and world range,
`row_38_s_citizen_0_19_is_set_down_where_theirs_is_on_run1918_s_ranges`). **Row 38 is whole**, 4,771 of 4,771 states
on all twelve lines (was units 3,181); row 78's world comes whole beside it (3759 → none).

### 17.2 Row 58

**Item 4914: the site-abandon disband, 4177 → 4595.** *The booking*: builds, leaders and world part on 4177, and
the solve fits theirs' builds sum exactly as ours with record `(2040, 0)` dropped. *The direction*: theirs acted.
The record is slot 1's `1/2040`, type 444 (`Other#30` in this crate's table), a computer's site placed on 2983 at
(24480, 16608), built from 3300 to `job_counter` 50,300 by 3802, struck from 3816 (each blow takes progress), and
unfinished all the way. On state 4176 both sides' builds lines agree with it at `damage` 409, `hits(0)` 474, and
`build_masks & 0x2000` set: `check_orphaned_buildings` marked it "no builder could be found" on the frame before
(the bit is in the line, `crates/sim/src/checksum/builds.rs`, so the mark is diff-backed). The blow of frame 4176
leaves `damage` 410 against `hits(0)` 473.

*The rule*: `Object::take_damage@00652020:345`–`:361`, the alive arm (`damage < hits`). After `flags |= 0x10` and
vslot `8`, a building (vslot `0x1c`) not active (vslot `0x4c` zero), whose owner is a computer (`leader_flags & 4`
clear), with `hits(0) <= 2 * damage` and `build_masks & 0x2000`, takes `disband(this, 0)` and the call returns 1.
`docs/LEADERS.md` §2.2 had it read whole (item 4152's second reading), and `damage_building` carried it as a SEAM
because no capture had shown it fire (`docs/AI.md` §13, parked 4455a). Ours kept the site standing.

*The build*: `damage_building` (`crates/sim/src/combat/fight/delivery.rs`) disbands it with `full` 0 (the unfinished
site's refund, `docs/CITIES.md` §9.2) and answers `Taken::Died` without `die`. So `do_damage`'s raze credit, score
and plunder run as on any non-zero return, and `buildings_lost` does not step. *The value diff*: on state 4177
ours' builds sum is theirs' as found, 3801112303 (ours was 3711928662). Leaders and world agree there too: leaders
first part on 4596 and world on 4595. `row_58_s_abandoned_site_leaves_on_its_blow_on_run1903` plays run1903's file
to 4176, asserts the mark, `damage` 409 and `hits(0)` 474, ticks once and asserts the site gone and the builds sum
theirs'. `a_computer_s_abandoned_site_is_disbanded_by_the_blow_past_half` (`crates/sim/src/cities_tests.rs`) holds
the predicate: an unmarked site and a person's marked site stand past half, and a computer's marked site stands at
98 of 100 and goes on the next point. Mutations through `tools/mutate.py`: the arm off fails the row's test on
"1/2040 is disbanded on 4177"; the owner's test dropped fails the unit test on the person's site.

*The re-score* (`SCORES_EIGHTH[2].moved`): units 4,178 → 4,595, builds 4,177 → 4,620, ammo 4,183 → 4,597, deaths
4,375 → 4,609, groups 4,216 → 4,602, guys 4,178 → 4,595, leaders 4,177 → 4,605, cities 4,336 → 4,784, items 4,698
→ 5,119, goods 5,058 → 5,275, world 4,177 → 4,595; still 1 line whole. **The first parting is 4595: units, ammo,
guys and world.** Units ours 1969154291 against theirs 3492006577, ammo 3123230878 against 2672408728, guys
3138965347 against 1682036107, world 360295786 against 3811946170. The other seven rows held. The eighth: 3 of 8
whole, 42 of 96 lines, reach 72 %, 85 % inside 6,001 (from 84 %). The leaf puts the eighth on `held_out::SPENT`
(`a_battery_with_a_row_s_leaf_test_is_spent` reads all eight).

*The solve on 4595* named nothing unique (338 unit records changed; ammo record 17 seven two-byte fits; world
773), so DECISIONS 167 §6 asked for a ranges take from about 4589.

**Item 4920: an army's target is a number in its owner's row, 4595 → 6808** (run1919's ranges; the story is
`docs/journal/2026-12-01-item-4920.md`). On 4595 only army 2/3 of player 2 parts: its Armed Supply Wagon `2/82` (TI
65) walks to ours (27432, 15048) against theirs (23592, 15048), and its escort's guard posts follow. Both sides walk
the muster halfway to the target on the 4594 tick (`docs/ARMY.md` §6 step 4, no draw). The target is `1/2040`, the
site disbanded on 4177, and by 4594 a new building of player 1 holds number 2040 at cell (22, 20). Halfway from
(39, 18) is theirs' (30, 19); ours walked to the dead site's cell, (35, 19). `ArmyData` keeps `target_o` and
`target_who` (`+0x30`, `+0x34`) and no uid. `Sim::armies_rebind_number` (`ai/army/send.rs`, through
`building_born`) repoints an army whose target is a dead building of the new one's owner and number. Tests:
`row_58_s_army_walks_to_the_building_that_holds_its_target_s_number` (the muster and `2/82`'s order on 4595) and
`a_building_that_takes_a_dead_target_s_number_is_the_army_s_target`. Every line now agrees past 6800. **First
parting 6808: builds**, ours 2312098299 against 435802624. Reach 72 % → 75 %, inside 6,001 85 % → 88 %.

**Items 4924–4944**: Obsidian, 6808 → 7026; a crew's angle (`1/250`), 7026 → 8008; a mine cap (`1/2067`),
8008 → 8435; a door's nocoll spot (`2/212`, ORDERS §5.7), 8435 → 8963; an unordered building keeps a unit whose
head order is no move (`0/2000` and `1/132`, COMBAT §8.6), 8963 → 9916; an occupant's disc (`1/114`,
COLLISION §3.2): **whole**.

### 17.3 Row 78

**From 3601: the round's group names the unit that holds number 0 now** (item 4917, run1911, the ranges take of
run1904's file; the frame, probe and reading are `docs/journal/2026-11-30-item-4917.md`). On 3601 every parted range
is who=0's Citizen at slot 332. It took number 0 on 3181 after the start's Explorer closed on 2298. Round 6's `group
[0]` and `move_to` move it on theirs. Ours resolved `Built::units`, the start's dead link, and moved nothing.
`Group::add@00714350` reads `objects[who][o]`, the holder on the package's frame, and `input::unit_numbered` does
now: the live link, else `unit_by_o`, else the dead link. It serves the pumped entries' 22 lookups.

| state 3601 | ours before | ours now | theirs |
|---|---|---|---|
| units record 0 (`0/0`) `x`, `y` | 3336, 29880 | 3351, 29861 | 3351, 29861 |
| units record 0 `orders_x`, `orders_y` | 3336, 29880 | 2712, 27192 | 2712, 27192 |
| groups record 2 `list[0]` | 2000 | 0 | 0 |

Now 6 of 12 lines whole, against 1. The first parting moves 3601 → 3759 (world). Held by
`row_78_s_round_on_3600_moves_the_citizen_that_took_number_0`. *Not established*: whether a dead target number that
no unit has taken since should resolve to nothing. Ours still hands it the dead unit.

**From 3891** (item 4922): piece 214's pivot node. 9 of 12 lines whole; first 3892, ammo.

## 17.4 Row 98, and the launch table's keys (the eighth)

**The seam walk names the leaf** (the pass of 2026-12-01; DECISIONS 168 §11; item 4925). `held_seams` had no walk of
the eighth. With one, row 98 enters `sim::data::launch::fallback` first on 3052, the state its ammo line first parts
on, and 1,656 times to its end. The pass's take (run1921, every parted line's ranges to 12,000) prints the state: ammo
records 0 and 4, two rounds of one volley, leave ours' figure's square, `launch_x`, `launch_y` (21647, 16870) on
both, where theirs leave (21713, 16919) and (21574, 16838); `sz` ours 1548 against 1519.

**The keys the three open rows ask of the table** (a print at the hook, run once on the eighth's score test and
reverted; `pass-1201/probe-eighth.log`), `gpiece`, `anim`, `starttime`, `node`:

| row | hook | keys | rounds | first state, against the row's first parting |
|---|---|---|---|---|
| 98 | `launch::fallback` | gpiece 241, anim 12, starts 1, 3, 7, 11, 14, 18, 22 and 26, nodes 0 and 1: sixteen | 1,656 | 3052, on it |
| 58 | `launch::fallback` | gpiece 15, anims 10 to 13, start 1, node −1: four | 128 | 3806, 3,002 before it |
| 78 | `launch::fallback` | gpiece 214, anims 10 to 13, start 2, node 2: four | 21 | 3892, one after it |
| 78 | `pivot::offset_at_unpinned` | piece 214, node 4 | 492 | 3891, on it |

*Diff-backed*: row 98's two ranges on 3052, and that piece 214's missing pivot node was row 78's
`des_turret_angles[0]` (item 4922, §17.3: built, and the row's units and guys come whole). *Read, not diffed*: that
the fallback is what parts rows 58 and 78's later lines. The eighth's `held_seams::FALLBACK` row pins the three counts as found.

**Item 4925 built the keys, all twenty-four, and the fallback fires on none of the eighth's walks** (1,805 rounds →
0; `COMBAT.md` §55.6). Piece 241 is the desert Fighter (`P40DES`): its sixteen keys are two points, one a node at all
eight frames, so two `launch::GUNS` rows, 29 under the figure. Piece 214 is the Culverin Mahout (`CULMAHOUT`): five
node-2 `BAYS` rows at frame 2, off run1324c's stored entries (run1579's `init_position` lacks the walk's). Piece 15 is
the Armed Supply Wagon: `init_position@00901820:63`–`:81` writes node −1 as a zero `AttachPos`, so its rounds already
left the figure's point at its height; `launch::bay` now answers that rule rather than the seam, and row 58 stands.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | ammo 0, 3052 | `launch_x, launch_y`, `sz` | 21647, 16870, 1548 | 21713, 16919, 1519 | as theirs |
| 98 | ammo 4, 3052 | `launch_x, launch_y`, `sz` | 21647, 16870, 1548 | 21574, 16838, 1519 | as theirs |

Row 98's first parting 3052 → 3170 (ammo); units 3106 → 5045, builds and leaders → 6558, guys → 5045, deaths stands
on 3522. Row 78: builds, ammo and leaders whole; with 4922's pivot, **row 78 is whole**, 12 of 12 lines. **Row 98's next
word**: ammo range 4, record 2 on 3170, `launch_x` ours 20749 against 20748; `angle` and `dx` follow.

**Item 4930: the 3170 round is the Fighter's left gun, and its row was a fit of eleven headings.** Record 2 is `2/103`'s
node-0 round of piece 239 (`FIGHTER`, `CHAR_ATTACK2` at frame 1, fired on 3169) from the figure's (20669, 16156) at the
whole degree 134. Item 853's `GUNS` row (−74266, 39505) sums `x` to 80.006 and truncates to 80, while the original's
`get_position` gives 79.9985 at its 314, so 79. No step of the arithmetic parts: the row lay outside the region that
holds every heading. run1579's `init_position` sweeps of 239's two nodes at frames 1 and 11 are one point per node, and
`fit_bay.py` fits them on 361 of 361 headings: node 0 (−74245, 39501), node 1 (73441, 39521), regions of 479 and 525
points. The old rows held 349 and 337.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | ammo 2, 3170 | `launch_x`, `angle`, `dx` | 20749, 1609760768, 1125575783 | 20748, 1609367552, 1125583000 | as theirs |

Ammo 3170 → 7846, agreeing 7,859 → 8,004; row 98's first parting 3170 → 3522 (deaths, standing). Not read.

**Item 4935: a lethal turn re-lays the crew about guy 0.** Deaths records 34 to 36 on 3522 are The Monarch `2/0`
(unit record 304, a patriot, `CREW_SIZE` 2), born and struck down inside frame 3521 by a direct blow (dtype 3,
hp −549). Guy 0's record agrees. The two crew records' `x`, `y` lie at the seat's offsets on ours, turned about 120°
from theirs. `Object::take_damage@00652020:364`–`:438`, reached only on a lethal blow, calls `Guy::set_angle(guy,
angle, 1)` on each figure, guy 0 first. `Guy::set_angle@005d9010`'s loop runs on `guy_num` (`+0xa2`) 0 alone and
puts each crew guy (`squad_size` `+0x304` to `guy_num` `+0xe8`) on guy 0's `x`/`y` plus its `track_dx`/`track_dy`
turned by the new angle, clamped where a track is non-zero, through `set_new_location(·, 1)`. Ours turned the angles
only. `Sim::relay_crew_on_turn` re-lays them before `CasualtyPose::apply`, reading `z` at the new point. A trackless
crew figure goes to guy 0's point; no record on file has tested that arm.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | deaths 35, 3522 | `x`, `y` | 3047, 31855 | 3313, 31892 | as theirs |
| 98 | deaths 36, 3522 | `x`, `y` | 3165, 31644 | 3074, 31901 | as theirs |

Deaths 3522 → 7907, agreeing 7,257 → 7,913. Row 98's first parting moves 3522 → 5045 (guys and units). Not read.

**Item 4938: a tile's height follows its surface.** Units and guys record 124 on 5045 are the desert Fighter `1/319`
(type 291, piece 241), flying home. Both sides level off at `z` 1267 on 5037. Ours climbs again on 5045, while theirs
holds to 5048. The cruise redraws agree (the original's trace on 5036 and 5044 values 43100 and 122, giving 1400 and
1600). What parts is `pitch_aircraft`'s ground `0x240` ahead on 5044. That is tile (115, 82), whose mask is `0x0510`:
a road, not ocean, with corners −42.03 and −49.92. `find_tcoord_z@008544a0` asks the surface on every call and gives
−45 there. Ours' `World::tile_z` kept an ocean's 0, refilled only when a corner moved. `World::surface_written` now re-takes
the height on a mask write into or out of ocean (parked 4938a).

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | units / guys 124, 5045 | `z`, `last_z`, `pitch` | 1269, 1267, `0x40000000` | 1267, 1265, `0x80000000` | as theirs |

Units 5045 → 7468 (agreeing 7,422 → 7,808) and guys 5045 → 7840 (7,454 → 7,840). Row 98's first parting moves
5045 → 6558 (builds and leaders). Not read.

**Item 4941: the British anti-air arms take the lineage.** Builds record 2004 on 6558 is who=2's site `2/2004`, type
524 (`RADAR`, 0x20c, the Radar Air Defense), placed there; who=2 is British (tribe 11). Only `constr_time` parts:
22556 is `30000 × 100 / 133`, `BRITISH_AA_SPEED`'s step. `Wall::update_construct_time@0063d560` asks `is(0x20b, 0)`
through the object's slot `+0xb8` (the type's `+0x60` when that is the base `ObjectData::is`), a lineage test; ours
asked the root's ident alone, so only the Air Defense Gun took it. Leader 2's two `encrypt` ranges (349, 376) part by
30 each, theirs higher: `TypeData::get_cost@00664090:988`–`995` takes `BRITISH_AA_COST` (25) off every good of the
same lineage, after the Maya arm, and ours carried no building arm (parked 4783a). Both arms now walk the lineage
(`build::construct_base`, `cost::Modifiers::british_aa_building`). The radius-search's `AIRDEFENSE` filter in
`enemy_air_defense_near` still reads the ident (parked 4941a).

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | builds 2004 (`2/2004`), 6558 | `constr_time` | 30000 | 22556 | as theirs |
| 98 | leaders 2, 6558 | `encrypt` (349), bytes 0..2 | `01 24` | `1f 24` | as theirs |
| 98 | leaders 2, 6558 | `encrypt` (376), bytes 0..2 | `ee 2c` | `0c 2d` | as theirs |

Builds 6558 → 9358 (agreeing 6,558 → 9,358) and leaders 6558 → 9775 (6,558 → 9,775); ammo, deaths, groups, guys,
cities, items, goods and world move to 9,730 and past. Row 98's first parting moves 6558 → 7468 (units, standing
since 4938). Not read.

**Item 4947: a wonder's activation takes its list entry on the call.** On 7468 the computer's sortie
(`Sim::computer_sortie`) re-sends who=1's desert Fighter `1/172` (type 291) on a patrol whose point parts: theirs the
wonder `2/2042`, activated on 7467 by a builder's `do_construct` ahead of the Airbase in the same pass.
`Build::activate`'s wonder arm calls `Wonders::init_wonder@0073c860` on the call (`docs/AI.md` §75.3); ours wrote the
entry at the pass's end (`note_wonders`). `Sim::init_wonder` is now called from `Sim::activate`.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | units 172 (`1/172`), 7468 | `order.x_pos`, `order.y_pos` | 10848, 25440 | 16800, 30816 | as theirs |

`print_ranges … 7466 7470` finds 0 ranges differing (2 on the base). Units 7468 → 9763 (agreeing 9,731 → 9,763).
Row 98's first parting moves 7468 → 9358 (builds, standing since 4941). Not read.

**Item 4959: the first Library is the lowest object number.** On 9358 who=2 queues research 555 at `2/2029` in
theirs and `2/2051` in ours. Item 4956's guess (theirs' `2/2029` scores higher) is killed by run1948's packet. `step4.py` on who=2's `Leader::produce_tech(555, 1)`, hooked at the
compare, scores `2/2051` at 3,000,000 and `2/2029` at 2,000,000 and picks `2/2051`, as ours does. The job moves
after the pick: `Build::queue_up@00620f40:73`–`:86` sends a Library's job (any type but `DISBAND`) to
`LeaderData::get_first_library@006db6c0` when that is not the building asked, and on the packet it answers 2029.
`get_first_library` walks `objects[who]` from 2000 up, by object number. Ours' `Sim::first_library` walked this
crate's building slots, and the slots are 157 for `2/2029` and 105 for `2/2051`, so the slot walk found 2051 first.
It now takes the lowest `index` among the libraries that qualify. `Sim::new_library`'s `own_index() >= first` now
compares object numbers as well (`+0xa` on both sides); the queue it moves follows the same answer. Killers:
`cities_tests::the_first_library_is_the_lowest_object_number_not_the_lowest_slot` and
`a_new_library_with_a_lower_number_in_a_later_slot_takes_the_queue`.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | builds 2029 (`2/2029`), 9358 | `queued`, `queue[0].type` | 0, −1 | 1, 555 | as theirs |
| 98 | builds 2051 (`2/2051`), 9358 | `queued` | 1 | 0 | as theirs |

Builds 9358 → 9768 (agreeing 9,358 → 9,768). Row 98's first parting moves 9358 → 9730 (world, standing since 4947).
Not read.

**Item 4972: a lethal turn's crew clears its disc where the turn laid it.** World record 2066, cell (26, 34)'s
collision block: on 9730 the Infantry `1/94` (TI 52) steps to (5, 5) and the Heavy Machine Gun `1/152` (TI 75) dies
under a direct blow. `Object::take_damage`'s turn re-lays its crew figure at (4, 3) ahead of `Unit::close`, so
`Objects::kill_guy@00659410` clears `radius[coll_size]` about the laid point and `1/94`'s disc keeps rows 5 and 6.
Ours cleared about the seat first. `close_unit` now re-lays first (`Sim::coll_kill_at`). Killer:
`combat::fight::tests::a_lethal_turn_s_crew_clears_its_disc_on_the_turned_offset`.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | world 2066 (cell (26, 34)), 9730 | `block.body` bytes 8, 10, 12 | `00 00 00` | `60 60 60` | as theirs |

`print_ranges … 9728 9732` finds 0 ranges differing (1 on the base). World 9730 → 9772 (agreeing 9,771 → 9,774). Row
98's first parting moves 9730 → 9763 (units, standing since 4959): record 36, `order.attack`, `in_range` 1 against 0,
`new_ord` 0 against 1. Not read.

**Item 4978: a cleared attack yields, fresh.** On 9763 the uid test clears who=1's Churchill `1/36`'s pair (its
`2/212`'s number went to an Infantry on 9762), and `2/98` strikes it. `Unit::target_opportunity@005fffc0` runs the
held-target block, mandatory test included, only for `-1 < ox && -1 < whom` (`:148`); a cleared pair falls to
`LAB_006004e7`, `kill_current_order`, and the tail adds the attack fresh. Ours re-pointed the old order. Killer:
`combat::fight::tests::a_cleared_attack_yields_to_its_attacker_with_a_fresh_order`.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | units 36 (`1/36`), 9763 | `in_range`, `ever_in_range`, `new_ord` | 1, 1, 0 | 0, 0, 1 | as theirs |

Units 9763 → 9783; row 98's first parting 9763 → 9783 (units, builds, guys, world): builds 2029 at (12768, 6624)
against (14304, 9696). Item 4983: who=1's Redoubt `1/2029`, the fort arm on 9782, draws agreeing.

**Item 4987: a −2 runner-up is foreign to a Fort.** run1959's packet (logger frame 9782), `step4.py` on who=1's
`produce_building(446, 2004, 1)` hooked at `006e23e7`: (16, 8) scores 35240 as ours, (18, 12) 560168, `(7000 − 1)
× 8 × 10 + 248`. Its `+0x10` byte is −2 (`Owner::Ambiguous`); the owner test halves only the leader's own or −1 and
asks `LeaderData::is_ally@006edb50`, whose `diplos[−2]` is `chat_status[6]`, 1 here. Ours halved. Killer:
`cities_tests::a_fort_counts_a_minus_two_runner_up_as_a_foreign_claim`.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | builds 2029 (`1/2029`), 9783 | `x`, `y` | 12768, 6624 | 14304, 9696 | as theirs |

First parting 9783 → 9937 (units): `1/123`'s target `68` against `2072`. Not read.

**Item 4991: the yield's range tests ask the slot, never the health.** `1/123` is who=1's Howitzer (TI 271, land,
packed, `0x840002`), holding an attack on who=2's unfinished `2/2072` (`construct_hits` 19, `damage` 180, `flags` 19,
both sides) in reach. On 9936 the Bazooka `2/68`'s round lands on it: `do_damage_round` → `target_opportunity` →
the attack-action arm (a probe, reverted). The shield sends a held building to `:212`–`:226`'s two
`ObjectData::is_in_range@006486b0` calls, whose head reads the object's `flags & 1` alone; the first answers in
range and theirs keeps the order. Ours asked the health-gated form, which reads `19 − 180` as gone, and yielded to
`2/68`. `take_yielding_attack` now asks `is_in_range_struck`. Killer:
`combat::fight::tests::a_shielded_unit_keeps_an_unfinished_building_in_reach_at_no_health`.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | units 123 (`1/123`), 9937 | `order.target` `ox`, `uid` | 68, 106 | 2072, 425 | as theirs |
| 98 | units 123 (`1/123`), 9937 | `in_range`, `ever_in_range`, `new_ord` | 0, 0, 1 | 1, 1, 0 | as theirs |

Every line but ammo whole to 12,001; ammo agreeing 10,013 → 11,993; first parting 9937 → 11787 (ammo).

**Item 4993: a land figure's release takes the ground under its own point.** Ammo record 2 is born on 11787:
who=2's Infantry `2/5` (TI 102, land) at `1/80`, launch (12772, 5269) on both sides. On 11786 its
unit is pushed to (12796, 5215) while its figure stands at (12792, 5208) (a probe, reverted).
`Guy::execute_events@005d99c0` takes the package's `z` from the figure's `+0x14`, which
`Guy::set_new_location@005d86f0` writes beside its `x, y` from the ground there: 390, and the node 120 above. Ours
read the ground under the unit, 391. `guy_release_events` now reads it under the figure's point. Killer:
`units::anim::tests::a_land_round_leaves_from_the_ground_under_its_figure_not_its_unit`.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 98 | ammo 2, 11787 | `sz`, `v1z` | 511, −1055935693 | 510, −1056145408 | as theirs |

`print_ranges … 11786 12000` finds 0 ranges differing (1 on the base). Ammo agreeing 11,993 → 12,001: **row 98 is
whole**, 12 of 12 lines to 12,001.

## 17.5 Row 138 (the eighth)

**The take** (item 4915): run1909, the scorer's one take of every parted line (`RNG_MASK=0xdfb`) to 12,000, row
138's only ranges record (DECISIONS 158 §2). **The first parting, 10235, is one group**: who=1's group 64 (army 1,
nine members, Horse Archers TI 187 and Slingers TI 82 among them) after its members' attack target `2/74` is gone.
Theirs re-issues the group's order (`order_num` 10 → 11, `form` 0, `facing` 1, `form_num` 9; members `MOVE_TO` and
`GROUP_ATTACK_TO` round the group's point (26688, 18816)). Ours keeps `order_num` 10, sets `form` −1 and gives every
member an ungrouped `ATTACK_TO` north-east, toward who=2's `2/181`, with a `GUARD` behind it. *Diff-backed*: the
ranges on 10235, both sides. *Not established*: which function issues either side's orders; `ai off` (10,202) is
not it, by its readers' count (`docs/journal/2026-11-30-item-4915.md`).

**Who issues it: the army's forming step, on its siege test** (item 4919). Both sides run `Army::do_forming@006f43c0`
for who=1's army 1 on 10234, at the same point (26688, 18816), the group's `o` on both. Its arm is chosen by
`ObjectsData::find_building(at, SEARCH_ENEMY, 1, 0x300, 0x200, FILTER_COMBAT)` and `count(COUNT_SIEGE)`, here 2
(the Trebuchets `1/37`, `1/38`, TI 266, TY 216). The army has `hurry` set, so a search that finds nothing takes the
move arm, `Group::action_move_to(…, ATTACK_TO)`, and theirs' record shows it: `order_num` 11, `form` 0. Ours' search
found who=2's city `2/2029` (build type 0, `attack` 80), 432 units off, and took the siege arm. There
`Group::action_siege_attack_to` anchors on `1/37`, whose cell and the point's share region 0, so it moves the
sub-group and gives the rest `action_guard` on the anchor: `form` −1, `ATTACK_TO` + `GUARD` (ours' backtrace:
`armies_process_all → do_forming_steps → group_action_siege_attack_to → group_action_guard`).

**The term: `FILTER_COMBAT` on a building.** ~~`Search::valid_filter@0067dbb0`'s arm at `0067debf` keeps an object
whose type has `+0x1e8` (`attack`) nonzero **and** `+0x2c8 & 0x10000`. On a building type the PDB names `+0x2c8`
`BuildTypeData::garrison_max`, so a city with an attack fails it.~~ The arm at `0067debf` is the **unit** arm (it reads
the units table, `0xc0aec0`). A building takes `0067de66`–`0067debc`, which refuses a city (`+8 & 0x20`): that is why
`2/2029` fails. Item 5006, §19.6.1. Ours asked `attack` alone. Built as
`Sim::army_enemy_combat_building_near`, called by both views (`do_forming`, `march_to_target`). ~~The search is still a
stand-in: one cell's distance and `active`, against the original's ring-1 cell chains and same-region gate.~~ Since
item 5006 it is `find_enemy_combat_building` at `0x300`: ring 1, the region gate, the building arm. Its tile
`vector_dist` (`65d461`–`65d4c8`) never binds against `0x300` on that ring. *Diff-backed*: row 138's states past
10235 (`SCORES_EIGHTH`). *Read*: the filter's two terms off the listing, and the field's name off the PDB.

## 18. Parity held out, ninth: rows 6 to 146, declared as the eighth (item 4923)

**The rule** (DECISIONS 168 §4): rows 6, 26, …, 146 of the order `Start:` counts, with the eighth's seats, team,
length and `kinded_rule` unchanged (§17), so its line as found reads beside the eighth's 3 of 8. Every row's own
lobby holds two seats, the human (tribe 4) and a computer of tribe 2, 12, 1, 21, 7, 8, 10 and 1. Each row adds
tribe 20, 21, 22, 23, 11, 17, 17 and 0, none of them already seated on its row. No row is refused. Unit `0` is a
Scout (TI 69) on 6, 46, 126 and 146, Elite Special Forces (77) on 26 and 106, an Explorer (71) on 66 and a Commando
(73) on 86, and slot 1's unit `0` is the same type. The crew is four Citizens on rows 6, 126 and 146 and twelve on
the rest. The camp is `0/2001` on every row.

**The declaration is `704beafdb`**: `HELD_OUT_NINTH`, `HELD_OUT_NINTH_SEATS` and `HELD_OUT_NINTH_HUMANS`, held by
`the_ninth_held_out_eight_are_the_rows_the_rule_names_seated_and_kinded`. It went red with row 6's crew bent by
one. No `item4923-*` file existed before it. The eighth's declaration, minting and files tests are shared helpers.

**Row 6, alone first** (run1925, lane 1; `docs/RUNS.md`): the client's draft, minted as
`item4923-row006-12000.rcx`, **whole on all twelve lines, 12,001 of 12,001 states**, pinned as found in
`SCORES_NINTH[0]`.

**Rows 26 to 146** (item 4932): drafted and minted as row 6 was, `--seat`/`--team` off `HELD_OUT_NINTH_SEATS`,
and taken one game at a time on pool lane 1 as runs 1937 to 1943 (`HELD_OUT_NINTH_RUNS`: a run number is reserved
once, so 4923's unspent 1926 to 1933 stay its own and the battery names each game's run). Each take's logged
`GAMEINFO` and players are its row's, key for key, the leaders' names aside (the original names its own leader on
every take, run1925's included). Each row is pinned as found; a row the original ended early carries `last`.

| row | run | whole | states | first parting | the solve |
|---|---|---|---|---|---|
| 6 | 1925 | 12 | 12,001 | whole | — |
| 26 | 1937 | 1 | 3,885 (the original's end 3,884) | ammo 1684; units, groups, guys, world 1803 | no fit: a round each side |
| 46 | 1938 | 6 | 12,001 | groups 11413 | one one-byte fit, record 64's `role` 13 → 15, 47 two-byte beside it |
| 66 | 1939 | 6 | 5,082 (the original's end 5,081) | units, guys 4326 | joint: `1/75`'s guy run, `turret_angles` byte 10, 0 → 14 |
| 86 | 1940 | 1 | 11,173 (the original's end 11,172) | units, groups, guys 1803 | no fit, no joint placement |
| 106 | 1941 | 1 | 3,331 (the original's end 3,330) | units, groups, guys, world 1803 | no units fit; guys' one, record 78's `guys.size[1]` 0 → 23, no joint |
| 126 | 1942 | 11 (12 since item 4942) | 12,001 | units 9328 (whole since item 4942) | two one-byte fits, −24 each, records 13 and 51 (neither the leaf) |
| 146 | 1943 | 12 | 10,431 (the original's end 10,430) | whole | — |

**As found: 2 of 8 whole, 8 taken** (`HELD_OUT_NINTH_LINE` `(2, 8)`). Five of the eight ended before 12,000 by the
original's own end. Rows 26, 86 and 106 all part on units, groups and guys on 1803, three frames after the human's
order frame 1800 (a round every 600): rows 86 and 106 first there, row 26 after its ammo on 1684. That is a supposition about a
shared cause, not a reading.

## 18.1 Row 66, and the table rows the ninth asks for

Item 4946; DECISIONS 169 §3. The pass's seam walk on `1cdd5df4e` (`pass-1201b/seam-table.txt`):
`sim::data::pivot::offset_at_unpinned` is first entered on row 66's first parting, 4326, 148 times, and
`sim::data::launch::fallback` on row 26's, 1684, 20 rounds; row 66 fires 35 such rounds from 4385, where its ammo
line parts, and row 86 fires 681 from 4124. No whole row enters either. **The keys** (a print at the two hooks on
the ninth's walk, reverted; `pass-1201b/probe-ninth.log`): pivot piece 1900 node 4, 148 entries; gpiece 1900 anim 10
start 12 (3 rounds), anim 11 start 12 (11), anim 12 start 13 (14) and anim 13 start 18 (7), node 0, row 66's; gpiece
247 anim 12, start 4 node 1 (10) and start 9 node 0 (9), and gpiece 209 anim 12 start 23 node 0 (1), row 26's;
gpiece 288 anim 12, start 1 node 1 (356) and start 4 node 2 (325), row 86's.

**Built by item 4946.** Piece 1900 is the Carabineer (TI 190) in the India set. Its block is the default's line for
line but the model and texture, and run1324c's packet stores its nine `AttachPos` rows as piece 139's, value for
value, at scale 1.0, so it is `pivot::SAME_AS` 139 as 140 and 1899 are. The original's pivot arm on that packet
answers all 4 × 92,416 cells and the node's 361 degrees as those rows do. Piece 247 is the Jet Fighter (TI 297,
air), whose two guns are `launch::GUNS` rows, 48 under the figure. Piece 209 is the Leopard Tank (TI 259, land),
with three `BAYS` rows. Piece 288 is the Submarine (TI 338, sea): its two tubes are the Attack Submarine's points at
its own 0.85, 178 under the water. Each was fitted by `fit_bay.py` over 361 of 361 headings, on run1579's packet
after `init_position` (247, 209) or on run1816's stored rows (288). **Row 66, 4326**: the unit is who=2's `2/75`,
not who=1's (TI 230). Its `turret_angles[0]` and `des_turret_angles[0]` read ours 42,926,080 against theirs
43,384,832; the bearing was taken from the hull's square, not from the saddle. Row 66 now has ten lines whole, with
units and guys first parting on 4723 (5,081 of 5,082 states). Row 26's ammo moves 1684 → 2080, so its first parting
is 1803's (§18.3). The fallback fires 736 rounds → 1, row 86's on 9756.

**Row 66, 4723: whole by item 4958.** Item 4954's solve placed the parting in who=2's Culverin Mahout `2/46`
(`TypeIndex` 264, land) and fit no field. run1946, the row's ranges to 5,081, names one field: guy 1, the crew
figure with no track, `last_x`/`last_y`/`last_z` ours (9108, 10156, 293), theirs (9123, 10133, 296), its own point.
On 4723 the walk steps both figures onto that point and figure 0 rolls `ATTACK3`. `Guy::inc_time`'s crew arm then
seats the crew with `Guy::set_new_location(crew, des, 1)`, after every figure's `Guy::move` head, and its `1`
writes `last` there. This crate wrote that seat for a tracked crew figure alone (item 4782). It now writes it for a
trackless one too, onto guy 0's body point (`docs/ANIM.md` §5.2). Row 66 is whole: 5,082 of 5,082 states on all
twelve lines. No other row moves.

## 18.2 Row 46

Item 4948. Six lines whole; groups part on 11413 and agree on 11,978 of 12,001 states, units and guys part on 11980,
ammo and world on 11981, builds on 12000. A landing on row 46 writes under this heading.

**Groups 11413 → 11980** (item 4948). The solve's one one-byte fit was the leaf: group record 64 (who=1, pool slot
0, army 2), `role` (`+0x34`), low byte ours 0x0d against theirs 0x0f, the whole word 0x150d0d against 0x150d0f. On
11412 who=1's Phalanx `1/212` (TI 133, land, role 0x50803, `ROLE_HOPLITE` among it) leaves army 2 for the empty
army 3, which takes pool slot 4 with `1/148` and `1/149`; both sides list the same 31 members on 11413. **The
direction: ours acted.** `Army::add_unit@006f9f40`'s push arm takes the squad out of the group its `+0x80` names
through `push_group`'s second walk, `Group::kill@00714110`, which calls no `find_role`. Ours' recount of the losing
army then ran `army_normalize`, whose `Group::normalize` tail re-roled the record without the Phalanx's bits. The
recount now keeps the word (`Sim::army_recount_after_kill`, shared with item 4551's `unseat_group`), and the record
reads 0x150d0f on 11413 as theirs does. Groups agree on 11,980 of 12,001 states and part on 11980 with units and
guys, which is the next word.

**11980: the draw ours does not make** (item 4953, a first act; nothing built). No line has a fit at 11980: units
none (Δa 7393), groups one one-byte fit (record 413, `id..march[47]` 0 → 167), guys two (Δa 2), and no joint
placement. The game seed agrees through trace frame 11978 and parts on 11979, the word's frame: theirs makes 34 game
draws and ends on 0x09fbedbb, ours makes 33 and ends on 0xfc0c48cc, which is theirs' seed before its 34th draw.
Ours' phase marks line up with theirs' draws index for index, except at index 3. Theirs draws there (seed
0xace1dc3e, value 54916) at `Unit::think_scout+0x125 < think_civilian_transport+0xf2 < think_scout+0xe0a`, and ours
draws nothing. The unit is who=0's `0/0`, the human's Scout (TI 69, land, by §18's declaration). Its region scan
draws `+0x941` on both sides and finds nothing, so the tail calls `think_civilian_transport(0)`. Theirs' transport
is refused at `5f41a2` and, with `unit_masks & 0x100` (auto-explore) set, calls `think_scout(1)` at `5f41bd`.
`think_scout`'s `param_1` arm (`5f6111`..`5f6135`) takes a random cell of the unit's region when the region is
larger than 5, `get(0, 0xffff) % size`, redraws up to 15 times while the cell's `WData.flags & 0x70` is set, and
sends the unit there `EXPLORE_TO` through the same one-member group as §9. Ours' `SimCivTransport::exploring` and
`think_scout` are SEAMs that answer `false` and `0` ("clear on every unit in every capture"), although ours has
carried the bit as `Unit::auto_explore` since item 4291. **The direction: theirs acted.** The build is the next item.

**11980 built: row 46 whole** (item 4957). `think_scout(1)` is built (`docs/SCOUT.md` §17): the transport's
`exploring` reads `Unit::auto_explore`, its refusal and no-island arms call `Sim::think_scout_with(u, true, …)`, a
region over five cells draws `coords[get(0, 0xffff) % size]` at `+0x125` (redrawn at `+0x19f` while the cell's
`WData.flags & 0x70` is set, at most sixteen times) and sends the unit there `EXPLORE_TO`, and the fall-through for
five or fewer stops re-entering at 64, a SEAM. Every line agrees on 12,001 of 12,001 states
(`SCORES_NINTH[2].moved`): on 11980 the units line was ours' Adler 1349504188 against theirs' 4173916573 and guys
1560321224 against 4243233994, and both are now theirs'; groups from 11980, ammo and world from 11981 and builds from
12000 follow. The draw count on 11979 was not re-probed; the twelve lines agreeing from 11980 on stand for it. No
other row of the nine batteries moved.

## 18.3 Rows 106, 26 and 86: 1803

Item 4949; DECISIONS 169 §3; run1945. Round 3's package on 1802 is the `attacked` kind, unit `0` onto slot 1's unit
`0`. Unit `0` is Elite Special Forces (TI 77) on rows 26 and 106 and a Commando (73) on row 86, and these three rows
part on 1803 on units, groups and guys. The ninth's four rows whose unit `0` is a Scout pass 1803, and so did the
eighth's row 98, Special Forces (75) onto a Scout. **Row 106's ranges** (run1945, to the original's end on 3,330;
`pass-1201b/print-row106-ranges.txt`): 18 ranges differ on 1803, sixteen of them `0/0`'s. Theirs holds no order on
1803 (`orders.count` 0, `path.length` 0), `dest_angle` 1937965056, `orders_x`, `orders_y` (14424, 30168) and
`unit_masks` 4110; ours holds one order and a path of three, `dest_angle` 0, (9624, 12696) and 4104. The target `1/0`
reads `unit_masks` 8650760 in ours against 8650764 and `guy_flags` 16 against 48, and groups record 3's `order_num`
1 against 2. Row 26's ammo on 1684 is §18.1's. A landing on these rows writes under this heading.

**The target is garrisoned, and ours dropped the order** (item 4949). On 1799 to 1803 ours' `1/0` is inside `1/28`,
off the map (`RON_DEBUG_UNIT`). Ours' `group_action_attack` returned on `Sim::struck`, which asks a unit's `on_map`, so
the move `0/0` took on 1800 stood: ours acted by not acting. `Group::action_attack@00712490` gates on the group's
`is_on_map` and `whom >= 0` and on nothing of the target's place. The guard now asks a unit's liveness alone (a
building's is unchanged), and the rest of the call is the swept `attack_view`. The value diff on 1803:

| row 106, 1803 | field | ours before | theirs | ours now |
|---|---|---|---|---|
| units `0/0` (TI 77) | x, y | 9708, 15003 | 9680, 15034 | 9680, 15034 |
| | `dest_angle` | 0 | 1937965056 | 1937965056 |
| | `orders_x`, `orders_y` | 9624, 12696 | 14424, 30168 | 14424, 30168 |
| | `path.length` | 3 | 0 | 0 |

Every line agrees from there: **row 106 is whole**, 3,331 of 3,331 states to the original's end: the ninth one more whole, 5 of
8 with item 4957's row 46. Row 26 now parts on 2449 (units, guys, world) and row 86 on 3685 (units, groups), neither read. That the three rows
shared a cause on 1803 was a supposition. The score confirms it, since one change moved all three.

**What our attack does there** (item 4950, §18.5's measure): on rows 26, 86 and 106, our walk without the 1802
package parts from the walk with it on the groups line alone, on 1803 and on every state to 2400. So in ours the
attack's only effect is the selection's record: unit `0` keeps 1800's move, which is the order and the path of three
above. On the ten whole rows the same package parts units, groups and guys on 1803.

**Row 26 on 2449: a follow's leg is reviewed** (item 4962; run1949, row 26's ranges to the original's end 3,884).
Round 4 on 2402 is `group([0]); follow(ox 0, whom 1)`. `0/0` (Elite Special Forces, TI 77, land, unit slot 28)
follows `1/0` (TI 77), and `do_follow` lays a `MOVE_TO` leg without the action bit. On 2448, `(frame + o) & 0xf` is
0 for `o` 0, so `Unit::work@0060d180:440`'s review runs on the leg. The action under the leg is the `FOLLOW`, so the
review calls `Unit::check_target_path@005e22d0`. Its type-`0xb` arm (`5e2876`–`5e290f`) measures `1/0`'s place
against the head leg's own `(x, y)`, which is `get_order`'s vslot `+0xb8`, `MoveOrder::get_move_order`. The distance
is past `0x900`, so the arm `repath`s. `do_follow` then lays a fresh leg toward `1/0`'s place, facing its heading,
and `do_move` plans it on the same frame without a step. Ours' review routed only attacks, casts and garrisons, so
its leg stood. Ours' view also called type `0xb` `BUILD_AT` and answered its pair `(0, 0)`. The review now routes a
`FOLLOW` with its leader as the target, and the pair is the head leg's destination. The value diff on 2449:

| row 26, 2449 | field | ours before | theirs (run1949) | ours now |
|---|---|---|---|---|
| units `0/0` (TI 77) | x, y | 8532, 16811 | 8522, 16851 | 8522, 16851 |
| | `angle` | 36241408 | 42860544 | 42860544 |
| | `dest_angle` | 537526272 | 1567686656 | 1567686656 |
| | `orders_x`, `orders_y` (the leg's end) | 9336, 7608 | 10776, 7320 | 10776, 7320 |
| guys `0/0`'s guy | `angle` | 168202090 | 42860544 | 42860544 (the guys line agrees to 2762) |

Row 26 now parts on **2763** (units, guys, world), read below. Row 86 holds at 3685.

**Row 26 on 2763: a follow rides its leader's host** (item 4965; run1949). On 2762 both sides hold `0/0`'s lone
`FOLLOW` of `1/0` (uid 6), and `1/0` is off the map, `inside_up` 150: it rides who=1's Freighter `1/150` (TI 322,
`TRANSPORTFREIGHTER`, uid 233) at (17729, 3823). On 2763 **theirs acted and ours killed**: ours' `do_follow` killed
the order on a leader not on the map. Theirs kept the order with `ox/whom/uid` (150, 1, 233) and `oxx/whose/uid2`
(0, 1, 6), and laid a leg toward the host facing the host's angle. `Unit::do_follow@005e65d0`'s head
(`5e6643`–`5e66fd`) does that swap: a target that is not active and on the map, a unit with `inside_up >= 0`, is
replaced by `ObjectData::get_inside@00651a80`'s host (the climb up `inside_up` through units) when the host is active
and on the map, and the leader moves to `+0x14`/`+0x18`/`+0x1c`. While the two differ, `oxx` is rewritten as the
leader's `get_captain` (vslot `+0xe4`). The tail (`5e6b5b`) takes the leader back and runs `Unit::work` (vslot
`+0x188`) when the host fails the test. Built: `FollowOrder::leader`, the swap, the tail, and the checksum printing
both triples. A host that is a building is not swapped onto (the order's SEAM). The value diff on 2763:

| row 26, 2763 | field | ours before | theirs (run1949) | ours now |
|---|---|---|---|---|
| units `0/0` (TI 77) | x, y | 13032, 7235 | 13069, 7217 | 13069, 7217 |
| | `dest_angle` | 756678656 | 541917184 | 541917184 |
| | `orders_x`, `orders_y` | 13032, 7235 | 17112, 5256 | 17112, 5256 |
| | `orders.count`; the `FOLLOW`'s `order.target` | 0; none | 2; (150, 1, 233) | 2; (150, 1, 233) |

Row 26 now agrees on 11 of 12 lines to the original's end 3,884. Units part on one state, **3000**:
`print_ranges … 2999 3001` reads one range, record 24, who=2's unit slot 232, TI 59 (`CARA`), at (13920, 32352),
`path[k].flags` ours 0, theirs 4. 3001 agrees again.

**Row 26 on 3000: a caravan's leg asks `get_tregion`, coastal arm and all** (item 4967; run1949). `2/24` is who=2's
caravan (TI 59, `CARA`, land) on a `TRADE_ROUTE`; on 2999 it stands on its leg's end at (13920, 32352), and on 3000
`do_trade` turns it at the city and starts the route's 54 nodes home. The top node after the pop is (13984, 32160),
an open-water node (tolerance `0x180`) in a cell flagged `0x100`. `do_trade@005ed270:546`–`556` asks
`WorldData::get_tregion@006b52e0` of that node and of the unit and, when the two differ, pops the node and pushes it
back with `flags | 4`. `get_tregion` answers a `0x100` cell's `region2`, the sea, on an ocean tile. Ours' leg asked the
plain cell region (`World::tregion`), which named the land on both. It now asks `tregion_alt`, which is
`get_tregion`. Theirs acted; ours' arm stood unfired. The value diff on 3000:

| row 26, 3000 | field | ours before | theirs (run1949) | ours now |
|---|---|---|---|---|
| units `2/24` (TI 59), top `path[k]` (13984, 32160) | `path.flags` | 0 | 4 | 4 |

`print_ranges … 2999 3001` reads 0 ranges on the built tree.

**Row 86 on 3685: an army ordered onto water is laid out as barges** (item 4969; run1958, row 86's ranges to the
original's end 11,172). On 3684 who=1's army 3 moves its groups 66 (29 members, leader `1/15`, TI 243), 72 (12,
leader `1/54`, TI 216) and 80 (5, leader `1/78`, TI 131) to (18633, 17219), and both sides' records agree on every
input: lists, `ox`/`oy`, `facing`, and each member's unit record. The point's cell is ocean. `Group::compute_form@
00707c80:74`–`77` hands `Form::categorize@0072e250` the destination's `(mask & 0x30) == 0x20` as `param_2`. On water
both of `categorize`'s passes size a land member (`type +0x218 == 0`) that may auto-transport (`unit_masks &
0x800000` without `unit_masks2 & 0x2000`) or carries `+0x2b4 & 0x10` as the group owner's
`current_upgrade(TRANSPORTBARGE)`, `MERCHANTFLEET` for a caravan. That type gives the category, the spacings and
`UBER_SIZE`. On land the same passes size a sea transport with a rider (`+0x28 >= 0`) as its head rider's type.
Ours sized each member by its own type (the module's stated limit, `docs/GROUPS.md` §6.4, item 4). So theirs laid each
group as one category, two ranks of six on group 72, and ours as several, its ranks staggered. **Theirs acted on a
rule ours lacked.** Built: `Sim::form_size_type` in `crates/sim/src/groups/form.rs`. The value diff on 3685:

| row 86, 3685 | field | ours before | theirs (run1958) | ours now |
|---|---|---|---|---|
| groups 66, 72, 80 | `o_dist` | 211, 179, 72 | 0, 150, 0 | 0, 150, 0 |
| group 72 | `off_x[1..5]` | −3, −7, −15, −3, −6 | −6, 7, −12, 13, −18 | −6, 7, −12, 13, −18 |
| | `off_y[1..5]` | 13, 0, 13, 6, 6 | 0, 0, 0, 0, 0 | 0, 0, 0, 0, 0 |
| units `1/15` (TI 243) | `orders_x`, `orders_y` | 18696, 17016 | 18648, 17208 | 18648, 17208 |
| units `1/54` (TI 216) | `orders_x`, `orders_y` | 18552, 17400 | 18600, 17352 | 18600, 17352 |

`print_ranges … 3684 3700` reads 0 ranges on the built tree. Row 86 now parts on **4965**, builds alone: one range,
record 2044, `near_o` ours 144, theirs 14. Units part on 4971, groups and world on 4985. The cargo arm rests on the
reading alone; no row reached it before its first parting.

**Row 86 on 4965: a submarine is no land asker's target** (item 4976; run1958). Record 2044 is who=1's Stockade
`1/2044` (type 441, land) at (14208, 18048). Its search runs on its 32-frame phase, frame 4964 (2044 + 4964 ≡ 0). On
4963 and 4964 both sides hold `near_o` 14, The Comrade `2/14` (TI 356), at `attack_dist` 3295. On 4964 the Submarine
`2/144` (TI 338, sea) stands at (16338, 20246), at 2868, and the units line agrees on both its records. Ours took it as
the nearest; theirs kept 14. **Theirs acted on a rule ours lacked**: `ObjectData::valid_target_const@006472c0`, at
`647450`–`647488` in the listing, refuses a domain-1 target that is a unit (vslot `+0x18`) whose type's `unit_flags`
(`+0x2b4`) carries `0x100000` when the asker's own type's `domain` (`ObjectTypeData +0x218`, `edi +0x18 +0x218`) is 0.
A Build's type is a `BuildTypeData`, so the read covers a building asker as it does a unit. Ours carried the arm only
in the swept model (`valid_target_const_steps`, item 3272). `Sim::valid_target` named it a SEAM, and the SEAM is now
the built arm. The value diff on 4965:

| row 86, 4965 | field | ours before | theirs (run1958) | ours now |
|---|---|---|---|---|
| builds `1/2044` (type 441) | `near_o`, `near_who` | 144, 2 | 14, 2 | 14, 2 |

`print_ranges … 4960 5000` reads 0 ranges on the built tree. Row 86 now parts on **5467** (units). Builds part on 5485,
guys on 5468, ammo on 5470, groups and world on 5471. Items are whole to the end. Ours ends the game on 11159; the
original ends it on 11172.

**Row 86 on 5467: a boat's attack handed to its passenger is the passenger's target** (item 4980; run1958; the story
is its journal). The Freighter `2/83` (TI 322) steps ashore on 5466 and hands the Flamethrower `2/134` (TI 131, land)
an attack on `1/55`. `do_move@005f7b30`'s ranged block asks of the action's target only its slot and `uid`
(`5f7ece`–`5f7f11`): the original keeps a unit's target in the order alone, and retargets on the phase's search
(`005f820a`, `docs/COMBAT.md` §37.2). Ours read `combat::State`'s copy, which `hand_over_orders` left empty. Built:
`Sim::hand_over_orders` sets the passenger's copy from its action attack while its `uid` is the order's. The value
diff on 5467:

| row 86, 5467 | field | ours before | theirs (run1958) | ours now |
|---|---|---|---|---|
| units `2/134` (TI 131) | `order.target` `ox`, `uid` | 55, 94 | 18, 43 | 18, 43 |
| | `order.attack` `in_range` | 0 | 1 | 1 |
| | `near_o`, `near_who` | −1, −1 | 5, 1 | 5, 1 |
| units `1/18` (TI 243) | `targeted` | 0 | 1 | 1 |

`print_ranges … 5440 5470` reads 0 ranges on the built tree. Row 86 then parted on **5484** (units, guys and world).

**Row 86 from 5484: a dead shooter's later rounds hold its number** (item 4985; the story is its journal). On tick
5483 the Artillery `2/158` (TI 269) makes a Freighter (TI 322), and ours seats it in who=2's number 24, theirs in 132.
24's last occupant, TI 137 (uid 46), dies on 4781 inside the ammo walk, killed by an earlier round while its own round
(slot 11) is still to step. `Ammo::inc_time@0067d380` bumps a dead shooter's `+0x32` as its first statement, at each
round's own step, and `Objects::inc_time@0065db70` walks the pool in slot order. So slot 11 bumps it on 4781, and the
number is held one frame past ours' 5483. Ours bumped every round ahead of the walk (`docs/GOLDEN.md` §156.1, parked
3873a). Built: `Sim::process_projectiles` bumps each non-crash round's dead shooter at its step, and `Sim::tick` no
longer calls `hold_frames_tick` (a test helper now). Test:
`fight::tests::a_shooter_an_earlier_round_kills_is_bumped_by_its_later_rounds`. Two mutations held: the bump dropped,
and the bump ahead of the walk.

| row 86, 5484 | field | ours before | theirs (run1958) | ours now |
|---|---|---|---|---|
| units `2/158` (TI 269) | `inside_up` (the Freighter's `o`) | 24 | 132 | 132 |
| units record 24 | `o`, `type` | 24, 322 | 25, 287 | 25, 287 |

`print_ranges … 5482 5486` reads 0 ranges. Row 86 then parted on **8965** (groups).

**Row 86 on 8965: a cleared group record a member joins names its player** (item 4988; run1958). Record 132 is who=2's
pool slot 4, a pushed group (`army` −1). On 8936 both sides empty it of `2/184` through `Group::kill`, whose
`Group::clear(-1)@00713e80` writes `who` (`+0x4a`) 0, and seat `2/182` through the record's own `Group::add@00714350`.
`add` writes `who` whenever its opening `get_num` reads 0 (`:22`, again at `:69`), so the record names who=2 again
with `stamp` 8936. On 8964 `2/182` is pruned, and `Group::normalize` writes no `who`: theirs prints `num` 0, `role`
0, `who` 2. Ours' groups line read `who` 0 off `GroupState::unlinked`, the `army` −1 link, which an `add` leaves. Built:
`GroupState::who_zero`, set by `clear` and `emptied`, unset by `copied` and by `seat_add` on an empty record, and read
by the groups line. Test: `groups::group::tests::a_cleared_record_a_member_joins_keeps_its_player_when_pruned_empty`;
the mutation that drops `seat_add`'s write held.

| row 86, 8965 | field | ours before | theirs (run1958) | ours now |
|---|---|---|---|---|
| groups record 132 (who=2, slot 4) | `who` | 0 | 2 | 2 |

`print_ranges … 8963 8967` reads 0 ranges. Row 86 then parted on **9467** (units, guys, ammo, groups; 88 ranges).

**Row 86 whole: a grouped move order follows the Form's leader** (item 4992; run1962, a packet at 9466). Theirs' `find_leader` answers `1/145` (TI 243) for group 83 as ours' does, but `action_move_near` hands
`add_group_move_order` `list[form+0x34]` as the order's `oxx` (`705f04`–`705f0e`), `Form::categorize`'s pick: on
water (`param_2` 1) `1/88`, `1/107` (TI 281) and `1/145` tie as the barge (item 4969) and `1/88`, first, leads. Ours
handed `group_find_leader`. Built: the grouped order takes `slots.o`. Test:
`groups::group::tests::a_grouped_move_order_follows_the_form_s_leader`.

| row 86, 9467 | field | ours before | theirs (run1958) | ours now |
|---|---|---|---|---|
| units `1/88` | top order, `path.length` | `ATTACK_TO` flags 4, 0 | `GROUP_ATTACK_TO` flags 5, 25 | as theirs |
| units `1/107` | `order.group` `oxx` | 145 | 88 | 88 |
| units `1/145` | orders, `path.length` | a group order, 27 | one `ATTACK_TO` flags 4, 0 | as theirs |
| groups 83 | `new_speed` | 36 | 27 | 27 |

`print_ranges … 9466 9470` reads 0 ranges; `score_recording`: twelve lines whole to 11,173. **Row 86 is whole.**

## 18.5 The kinds measure

Item 4950; DECISIONS 168 §4, 169 §6; parked 4886a. `diff::held_out::tests::the_kinds_that_take_effect_on_each_row`
(ignored, about 16 minutes in release) walks every row of the eighth and the ninth on its file. At the first package
frame of each of the nineteen kinds ([`KINDS`], one a round, on `600 r + 2`) it clones the walk. The clone steps on
without that kind's packages (`Stream::without_frames`), both walks run to the next round's frame, and the twelve sums
are compared on every state between. A kind takes effect on a row where they part. The print gives one line a row:
each kind's first parted state as an offset from its package, the lines parted on that state, and how many of the
twelve part anywhere in the window (`quiet`, `unreached` past the row's last state). On a whole row the sides agree
on every state, so ours speaks for both. On a parted row it speaks for ours.

On the ten whole rows, as the measure printed on `48bb21b70`:

| kind | took effect | quiet | first state's lines |
|---|---|---|---|
| right-pressed, boxed, attacked, gathered, paused | 10 of 10 | | +1 |
| followed | 9 of 10 | row 78 | +1 units, groups, guys |
| marketed, city-gathered | 8 of 8 | | +1 leaders; +1 builds, groups |
| unqueued, repeated, garrisoned, buildmasked, stanced, toggled | 7 of 7 | | +1, toggled +150 on leaders |
| disbanded, auto-explored | 6 of 6 | | +1 |
| hotkeyed | 6 of 7 | row 58 | +1 groups alone |
| chatted, renamed | 0 of 10, 0 of 7 | every row | |

- **Two kinds are invisible to the twelve sums**: the chat and the rename are quiet on every row that reaches them.
  They are the measure's control: two clones fed the same stream less a package that writes nothing summed agree on
  every state for 600 frames.
- **A groups-only parting proves only the selection.** Every kind's package but chatted, unqueued, marketed, renamed
  and toggled opens with a `group`, and the groups line sums the selection's record. Hotkeyed parts on groups alone on
  every row it takes, and so does repeated on row 18. Whether the hot key's own effect is summed is not established.
- **Paused's package carries a rally** (`gather_point` on the capital) between its two pauses, so its effect is the
  rally's. Whether the pause itself does anything summed is not separated.
- **The AI toggle shows on the 150th state**, on leaders.
- **Followed is quiet on row 78.** The start's Explorer `0/0` closes on 2298 and a Citizen takes the number only on
  3181 (§17.3), so the follow on 2402 groups no live unit. The sides agree there on every state, so both ignored it.
  It is quiet on row 26 too, which parted on 1803 before it.

## 18.4 Row 126

**Row 126 whole** (item 4942; run1944, the units line's ranges to 12,000). The one range parted on 9328 is the
Citizen `1/13`'s (TI 50) unit `z`, ours 94 against theirs 102, standing still on its `BUILD` of `1/2019`; its
figure's `z` agrees. Ours held 94 since a terraform it stood beside without being on any walked cell's chain
(`crate::units::stored_z`), over ground that reads 102. On 9328 who=1 gains an age, and
`Leader::gain_tech@006dcb60`'s age arm (`:2376`) calls `Unit::set_new_location(u, x, y, 1, 1)` on each of the
leader's units at its own point. Both of that function's moved tests then fail and it goes to `LAB_005f9033` (`:63`,
`:119`–`:127`), which writes `+0xc` from `find_tcoord_z` at the tile. Ours' `Sim::age_snap_units` seated the
figures' heights and kept the unit's held one. It now drops it too: units 11,256 → 12,001, the row whole, and the
ninth's line 2 → 3 of 8. Neither of item 4932's two fits was the leaf (the solve's −24 on record 13 sat on
`y_internal[3]`, the leaf's +8 on `z`).

## 19. Parity held out, tenth: rows 16 to 156, declared as the ninth, to 24,000 frames (item 4951)

**The rule** (DECISIONS 169 §4): rows 16, 36, …, 156 of the order `Start:` counts, a residue no battery has used,
with the ninth's seats, team and `kinded_rule` unchanged (§18). **The one change is the length**: each file closes on
24,000 (`TENTH_FRAMES`), the human's rounds run on every 600 frames to 23,400 (`TENTH_ROUND_LAST`, thirty-nine
rounds), and the nineteen kinds run **a second time**, round `r` taking `KINDS[(r − 1) mod 19]` for `r` ≤ 38 and
round 39 none (`kinded_orders`). Its first 11,400 frames are the ninth's orders package for package; the second
pass is the first moved by 11,400 frames on the start's objects, nothing filtered, so its `toggled` turns the
computers' AI back on from 21,602 and its `right-pressed` names the Citizen the first `disbanded` sent away
(`the_tenth_s_orders_are_the_ninth_s_run_on_with_the_kinds_twice`).

Every row's own lobby holds two seats, the human (tribe 4) and a computer of tribe 11, 5, 6, 6, 15, 1, 9 and 22.
Each row adds tribe 20, 21, 22, 23, 11, 17, 17 and 0, none of them already seated on its row; the human and the
added computer are team 0 on rows 16, 56, 96 and 136, the two computers team 1 on rows 36, 76, 116 and 156. No row
is refused.

| row | first capture | `MAP_STYLE` | `DIFFICULTY` | ages | unit `0` (and slot 1's) | crew |
|---|---|---|---|---|---|---|
| 16 | run1119 | 11 | 0 | 0..7 | Scout, TI 69 | 4 |
| 36 | run1195 | 18 | 5 | 1..1 | Scout, TI 69 | 12 |
| 56 | run1274 | 18 | 5 | 2..2 | Explorer, TI 71 | 12 |
| 76 | run1341 | 14 | 5 | 3..3 | Explorer, TI 71 | 12 |
| 96 | run1402 | 14 | 4 | 6..6 | Special Forces, TI 75 | 12 |
| 116 | run1541b | 14 | 0 | 0..7 | Scout, TI 69 | 4 |
| 136 | run896 | 7 | 3 | 0..7 | Scout, TI 69 | 4 |
| 156 | run990 | 7 | 3 | 0..7 | Scout, TI 69 | 4 |

The crew are Citizens (TI 50); the camp is `0/2001` (building type 4) on every row. **Four first-age starts and
four later-age**, and each later-age row's `ENDING_TECHNOLOGY` is its start: those four never leave their age, so
what the length adds there is the same age played on, not the next one.

**The declaration is item 4951's first commit**: `HELD_OUT_TENTH`, `HELD_OUT_TENTH_SEATS` and
`HELD_OUT_TENTH_HUMANS`, held by `the_tenth_held_out_eight_are_the_rows_the_rule_names_seated_and_kinded`; the
battery `TENTH` is `run1950 + k`, off `SPENT`, on `BATTERIES`, with its seam walk and an empty `FALLBACK` row. No
`item4951-*` file existed before it.

**Its line is read three ways** (DECISIONS 169 §4): as found at its last state; inside the first 12,001 states,
beside the eighth's 3 and the ninth's 2 of 8; and by start age (`AS_FOUND_BY_START_AGE`).

**Row 16, alone first** (run1950, lane 1, 50 minutes; `docs/RUNS.md`): the client's draft, minted as
`item4951-row016-24000.rcx`, its logged lobby the declared one key for key. **Whole on all twelve lines to 12,000;
units part first on 12001**, the state after round 20's package on 12,000, the first round past the ninth's length
and the second pass's first kind (`right-pressed`, naming the Citizen round 18's `disbanded` sent away), beside the
round's queue and move. Eleven lines part by 13904; walls stay whole. Pinned as found in `SCORES_TENTH[0]`,
`HELD_OUT_TENTH_LINE` (0, 1). That the parting is the round's is a supposition by its frame, not a reading.

**Row 36** (run1951, lane 1, 14 minutes): **whole on all twelve lines to the original's end, 6,644 of 6,644
states**, pinned with `last: Some(6643)`. It starts in age 1 and stays there, and it is the first later-age start
whole as found in the kinded batteries: `AS_FOUND_BY_START_AGE` (5, 9), (0, 7) → (5, 10), (1, 8). **The tenth reads
1 of 2 taken** (`HELD_OUT_TENTH_LINE`). Rows 56 to 156 are minted (`item4951-row<RRR>-24000.rcx`) and untaken: the
chain stopped before run1952 on its disk guard, 30 GB against 31.

## 19.1 Row 16

Item 4973; DECISIONS 170 §5. Row 16 (run1950) is whole on all twelve lines to 12,000 and parts on 12001 on the units
line, the state after round 20's package; groups part on 12179, guys and world on 12180, and every line but walls by
13904. **The solve** (the pass of 2026-12-01, third; `tools/adler_solve.py … units 12001`,
`pass-1201c/solve-row16.txt`): ours 1301137991 against 1789839942, the line 58,155 bytes (58,043 the state before),
`Δa` 65520 and `Δb` 7457. One one-byte fit: units record 0, range 8 (`collide_frame..play`), byte 33, ours 1 against
0; thirty-nine two-byte fits beside it, most in the same range. The line is shorter than Adler's modulus, so the fit
is a candidate and not a finding (DECISIONS 170 §2): the field behind the byte is not named here, and neither is what
the package does to record 0. No leaf is built off this row before §19.2's six are pinned (DECISIONS 170 §4). A
landing on this row writes under this heading.

**The leaf: a person's move ends AUTO EXPLORE** (item 4973). The byte is `+0x48 + 33` = `+0x69`, the second byte
of `unit_masks`, so bit `0x100`: the AUTO EXPLORE mark, which this crate carries as `Unit::auto_explore` since item
4291. Record 0 is who=0's `0/0`, the Scout (TI 69, land); the first pass's `auto_explored` round set the mark, and
round 20's `right-pressed` on 12,000 gives the Scout a `MOVE_TO` with the action bit (the solve's own diff: record
(0, 0)'s orders turn into a path on 12001). **The direction: theirs acted.** `Unit::work@0060d180:73`–`:77`, on a
frame whose front order is not `ATTACK`, clears `unit_masks & 0x100` when that order carries the action bit (`flags
& 4`) and is not `EXPLORE_TO`. Ours had the step (`work_gate_steps`, item 3348) over a view whose `mask_100`
answered false, from before the bit was carried. The value diff on 12001, units record 0, `collide_frame..play[33]`:
theirs 0, ours 1; built, ours 0. `Unit::unpack_merchant@006038e0:21`'s clear, ahead of its cast, is built beside it;
no capture reaches it yet. **`Group::action_halt@0070d0c0`'s clear at its tail is not**: the same stub
(`SimHalt::clear_mask_bit`), built, parted the 2017 sample on 12663 — a units record whose `unit_masks` theirs prints
`0x10a` and ours `0xa`, beside groups record 198's `order_num` 2 against ours 1 — and the ninth's row 126 on 11403,
and with it stubbed again both are whole. So this crate halts a group, or a member, that the original does not; which
is not read (parked 4973a).

| row | found | moved (item 4973) |
|---|---|---|
| 16 | units 12001; groups 12179; guys, world 12180 | **whole on all twelve lines, 24,001 of 24,001** |
| 116 | units 12001; groups, guys 12185 | **whole on all twelve lines, 24,001 of 24,001** |
| 136 | units 12001; groups, guys 12125 | units, builds, guys, world 22561; leaders 22567; groups 22726; cities 22751; ammo, deaths, items, goods whole |

The tenth reads **3 of 8 whole** (`HELD_OUT_TENTH_LINE` (1, 8) → (3, 8)) and joins `SPENT` at this leaf (DECISIONS
170 §3, §4). Tests: `row_16_s_scout_drops_auto_explore_on_round_20_s_right_press` (rondata; a mutation answering
`mask_100` false turns it red), `a_person_s_move_takes_the_auto_explore_mark_off_and_an_explore_keeps_it` (sim). **Not established**: the
halt's clear (above), and `Army::stop@006f9180`'s member tail (this crate has no `Army::stop`), are not built
(`Leader::check_transport@006bc5f0`'s `& 0xfffffeff` is on the leader's word, not a unit's); row 136's new parting on
22561 is not read.

## 19.2 Rows 56 to 156, as found

Item 4971; DECISIONS 170 §4. The six takes are run1952 to run1957, each made by
`~/Library/Caches/attrition/gates/item-4951/chain.sh` (pool lane 1, `--end-frame 24000 --allow-early-end`), each
pinned as found in `SCORES_TENTH` from `the_tenth_held_out_games_score_as_pinned`'s print. A row the six leave open
takes the next heading, §19.3 on, at its minting.

**The original ends a later-age game itself.** A take that stops before 24,000 is the game's own end, not a short
take: each gamelog closes on `Creating Report … GameInfo closing` on the game's last frame, before the scripted
`24000 !quit`, as row 36's run1951 did on 6644. Run1953 had no page-fault relaunch and ends the same way. The hook's
sets span `-1..last−1` whole, so each such row is pinned with `last: Some(N)`. Why the original ends these games
(a victory condition, the age's end) is not read here. **A first-age game can end too** (item 4982): row 156's
run1957 closes the same way on 12668, so the end is not the later-age start's alone.

| row | run | start age | states | lines whole | first parting | solve on the first parting |
|---|---|---|---|---|---|---|
| 56 | run1952 | 2 | 6,876, to 6,875 | 9 | ammo 4368; units, leaders 4679 | ammo: no fit (1,717 bytes; a new record 10) |
| 76 | run1953 | 3 | 4,340, to 4,339 | 11 | leaders 3971, that state alone | leaders: one byte, record 1, `who..ally_mask[2024]` 2 → 3 |
| 96 | run1954 | 6 | 24,001, the full length | 1 (walls) | world 2489; ammo 3604; units, groups 5344 | world: four one-byte fits, each 0 → 33 |
| 116 | run1955 | 0 | 24,001, the full length | 3 (walls, ammo, deaths) | units 12001; groups, guys 12185 | units: one byte, record 0, `collide_frame..play[33]` 1 → 0 |
| 136 | run1956 | 0 | 24,001, the full length | 1 (walls) | units 12001; groups, guys 12125 | units: one byte, record 0, `collide_frame..play[33]` 1 → 0 |
| 156 | run1957 | 0 | 12,668, to 12,667 | 1 (walls) | units, leaders 1375; guys 1377; world 1378 | units: no one-byte fit (6 two-byte); leaders: no one-byte fit (`Δa` 0, `Δb` 20) |

**Row 96** (run1954, 49 minutes, item 4979): the first of the six to run to 24,000. World parts first on 2489
(2,489 of 24,001 agree), ammo on 3604, and units, groups, guys and builds from 5344; walls alone stay whole. The
world solve on 2489 (314,273 bytes, `Δa` 33, `Δb` 34600) fits four single bytes, each ours 0 against theirs 33:
record 2515's `cell[11]` (range 2539), the `mask` at 42747 and at 108268 (range 3624, record −1), and record 3's
`danger[989]` (range 3632), beside 240 two-byte fits. Four fits of one value say the change is one byte of 33; which
of the four is not read here.

**Row 116** (run1955, item 4979): first age, **whole on all twelve lines inside the first 12,001 states and parting
on 12001, units first, as row 16 does**; groups and guys on 12185, world 12186, builds 12206. The units solve on
12001 (65,795 bytes, `Δa` 65520, `Δb` 65338) fits one byte, **the same as row 16's**: units record 0,
`collide_frame..play[33]`, ours 1 against theirs 0, beside 76 two-byte fits. Two first-age rows with one fit on the
state after round 20's package make §19.1's candidate stronger, though not yet a reading.

**Row 136** (run1956, 52 minutes, item 4982): first age, **whole on all twelve lines inside the first 12,001
states and parting on 12001, units first, as rows 16 and 116 do**; groups and guys on 12125, world 12126, builds
12142, leaders 12176; walls alone whole to 24,000, ammo and deaths parting late (23715, 23805). The units solve on
12001 (`tools/adler_solve.py …row136-24000.rcx ~/ron-golden/run1956 units 12001`; 41,232 bytes, `Δa` 65520, `Δb`
24380) fits one byte, **the same as rows 16's and 116's**: units record 0, `collide_frame..play[33]`, ours 1 against
theirs 0, beside 39 two-byte fits. Three first-age rows of the tenth, on three maps (11, 14 and 7), now part on the state
after round 20's package with one candidate between them.

**Row 156** (run1957, 26 minutes, item 4982): first age, and **the one first-age row of the tenth that parts
before 12001**, and the first the original ends itself (closing frame 12668, `GameInfo closing`; pinned `last:
Some(12667)`). Units and leaders part together on 1375 (1,375 of 12,668 agree), guys on 1377, world 1378, builds
1397, groups 1430; walls alone stay whole. The units solve on 1375 (16,959 bytes against 16,877 the state before,
`Δa` 65408, `Δb` 22389) fits no single byte and six adjacent pairs; against our own state before, unit record (2, 1)
grows 667 → 749 bytes on that state, its `orders.count` 0 → 1 (whether theirs does is not read). The leaders solve (87,529 bytes, the length unchanged, `Δa` 0, `Δb`
20) fits no single byte and 460 pairs, every one a 20 moved one byte along leader record 0: a word's bytes shifted,
not a value changed. Neither is read here; the row's item opens on a ranges take on 1375 or on the order our unit
(2, 1) takes there.

**Row 56** (run1952, 15 minutes, one page-fault relaunch at 4.6 s): ammo parts first on 4368 (6,603 of 6,876
agree) and units and leaders on 4679 (5,321 and 6,246). The ammo solve (`tools/adler_solve.py … ammo 4368`) fits
nothing: the line is 1,717 bytes against 1,616 the state before, `Δa` 506, and ours adds ammo record 10 on that
state; no one-byte, two-byte, drop or revert fit. The units solve on 4679 (173,192 bytes, above the modulus) fits
one byte, record 21's `myhits..launch_frames[8]` 255 → 206, 311 states after ammo parted. The row holds no ranges;
its opening is a ranges take on ammo (DECISIONS 170 §2). **Whole since item 4995** (§19.4): the Brig's launch keys.

**Row 76** (run1953, 10 minutes): eleven lines whole on every state, and leaders whole on every state but 3971,
agreeing again from 3972. The solve on 3971 (87,683 bytes, `Δa` 1, `Δb` 56514) fits one byte: leader record 1 (the
computer `who` 1), `who..ally_mask[2024]`, ours 2 against theirs 3, beside sixteen two-byte fits in the same range.
The line is longer than the modulus, so the one-byte fit is the solve's own answer; ~~the field behind byte 2024 is not
named here~~ it is `att`, and the row is whole since item 4990 (§19.3).

**The line, as it stands** (all eight rows taken, item 4982): 1 of 8 whole at its last state
(`HELD_OUT_TENTH_LINE` (1, 8)); inside the first 6,001 states 4 of 8 and inside the first 12,001 4 of 8 (rows 16, 36,
116 and 136); by start age, first-age 0 of 4 and later-age 1 of 4, the kinded batteries' `AS_FOUND_BY_START_AGE`
(5, 13), (1, 11). Of the four later-age rows one is whole (36) and three part by 4368 at the latest (56, 76, 96). Of
the four first-age rows three are whole to 12,000 and part on 12001, each on the same one-byte fit (16, 116, 136),
and one parts on 1375 (156).

## 19.3 Row 76 from 3971: `gain_tech`'s Civic-4 arm (item 4990)

**Row 76 is whole on all twelve lines to the original's end 4,339** (leaders 4,339 → 4,340 of 4,340; the tenth
(4, 8) → (5, 8), after §19.4's row 56). §19.2's one-byte fit held: byte 2024 of the `who..ally_mask` range is `LeaderData +0x7f0`, `att`,
the attrition strength (`docs/LEADERS.md` §5), on leader record 1 (the computer `who` 1).

**The value diff, on 3971.** Ours' leader 1 against our own state before (`adler_solve.py`'s `changed (1, 0)`):
`wonder_mark` 1 → 2, `wonders_built` and `wonders_held` 1 → 2, `num_queued[530]` 1 → 0 (530 is `0x212`, the
Colosseum), and the Civic epoch word 3 → 4. So on 3971 who=1 finishes its Colosseum and gains its fourth Civic
epoch, and every other leaders byte agrees with theirs there. Theirs' `att` reads 3 (`attrition_improved[1]` 2 under
the Colosseum's 50 %), ours 2; on 3972 both read 3.

**The direction is ours late.** Ours recomputes `att` only on the `0x4000000` fold of the next
`Leaders::process_all`, which is the rule for a source that arrives after the frame's fold (§5.2's timing).
`Leader::gain_tech@006dcb60:427`–`:436` (listing `6dd38d`–`6dd3db`) adds an eager arm at the function's top level,
ungated by the console or the game kind: when the gained type answers vslot `+0x38` (an epoch type), its techtype
`+0x14` is 1 (Civic), and the Civic word (`LeaderDataEncrypt +0xec ^ 0x63187`, incremented at `:229`–`:233`) then
equals `constants +0xad4`, `CTW_WONDER_MIN_CIVICS` (`rules.xml`, 4), it calls `calc_pop_cap`, `calc_anti_attrition`,
`calc_attrition` and `Region::fix_borders@00680f60` (every region's resume index zeroed) on the spot. The Colosseum,
activated earlier in 3971's `Objects::process_all`, is therefore in theirs' `att` on 3971.

**Built** (`crates/sim/src/tech/gain.rs`, `Sim::gain_tech`): the arm, after the paid goods and before the border
arm, which already carries `fix_borders`' half for every Civic epoch; `Tuning::ctw_wonder_min_civics` loads the
constant. The solve on 3971 then reads `agree`, and the tenth's score test moves row 76 alone. The killer
`cities_tests::the_fourth_civic_epoch_recomputes_att_on_the_gain` gains Civic 1 to 5 over a finished Colosseum;
two mutations through `tools/mutate.py` held (the eager `calc_attrition` dropped; the level test widened to `>=`).

**The arm reads the state of `:427`, not the cascade's end.** Built on live state, the arm parted three whole
rows on leaders for one state: the second's row 110 (run1735) on 2786, record 2's `att` **ours 8 against theirs 4**,
and the fourth's row 95 and the seventh's row 28 on 2749. On 2786 who=2, a Russian, gains Divine Right (568) and its
fourth Civic epoch. The pass read the tech mask's bit set at `:303`, ahead of the arm, so the gained bit is not the
reason. A packet a frame before (run1961, logger frame 2785) with `step4.py` on `gain_tech` from who=2 shows the
reason: `calc_attrition`'s walk (`6cdeb3`–`6cdee1`) finds `has_preq` true on `ATTRITION1` and `ATTRITION2` and false
on `ATTRITION3`, whose preq is `PATRIOTISM` (`0x256`), so two steps give `attrition_improved[1]` 2, and the Russian
scaling doubles it to 4. Patriotism arrives in the same `gain_tech` *after* the arm: the nation's free attrition
techs (`6df58b`–`6df62c`: tribe bonus `0xd` and `constants +0x750`, `RUSSIAN_ATTRITION_UPGRADES`; each of
`ALLEGIANCE`..`NATIONALISM` whose preqs hold and one of whose preqs is the gained type) call `gain_tech` through
`0x471110` from `0x6df620`. Ours' `TechTree::gain` ran that rule (its step 13) before `Sim::gain_tech` read the
state, so it counted three steps. The fold on 2787 counts three on both sides (8). Before `:427` the only cascade is
the CtW-only Liberty loop (`semaphore & 2`, `:250`–`:291`).

**Built**: `TechTree::gain` emits `Gained::CivicEpoch` with a copy of the player's tech state after the bit and the
counters, ahead of steps 11 to 13. The arm swaps that copy in for its three calls and runs once for each such event
whose Civic word reads 4, including one a cascade gains. The killer
`cities_tests::the_civic_four_arm_counts_the_steps_before_the_free_attrition_techs` gains Civic 1 to 4 for a nation
with power 13 and a free-tech rule over four steps, the third needing the fourth Civic.

**Not established.** The pop-cap half is ours' wholesale `recompute_pop_caps` rather than one leader's
`calc_pop_cap`; ours has no lag on that value, so the two agree, and no capture parts on it. Whether the Colosseum
always activates before the epoch's gain within one pass is this game's order, not a rule.

## 19.4 Row 56: the Brig's three launch keys (item 4995)

DECISIONS 171 §2; run1963. **Row 56 is whole: 12 of 12 lines on 6,876 of 6,876 states, to the original's end
6,875** (as found: 9 lines; ammo first on 4368, units and leaders on 4679). How it was established, and what backs it:

- **The key, by a diff.** The pass's seam walk put 42 of the row's rounds through `sim::data::launch::fallback` from
  4368, all of piece 281 at start 4. Piece 281 is the unitrules record of the **Brig** (`TypeIndex` 331, sea; `GRAPH`
  `BRIG`, `BRIG-DEFAULT-AGE0`). Its `RELEASEEVENT`s are the three keys exactly: `InvisibleAmmo` at 333 ms (frame 4),
  node 0 of `CHAR_ATTACK1` and node 1 of `CHAR_ATTACK2` and `CHAR_ATTACKWALK`. The anims are the Sloop's (piece 277)
  on another model, `light_ship_brig_dutch.bh3` at `RData +0x88` 0.6, so the Sloop's rows do not carry over.
- **The measure.** None of the 185 packets on disk stores the piece (`get_position.py … entries 281`, `pos_num` 0 on
  each). `sweep_keys.py` wrote the three keys by `GraphicPieces::init_position@00901820` on run1579's packet, as items
  4925 and 4946 did, and swept each at 361 headings. `fit_bay.py` fits all three on 361 of 361. Node 0 is right
  25,685, fwd 170, dz −2 (438 points), and node 1 is right −85,711, fwd 23,880, dz 69 (338 points). The two node-1
  sweeps are one sweep, byte for byte. These are three `BAYS` rows. The oracle is outside git, under
  `~/ron-data/lab-experiments/2026-12-02-item-4995/`.
- **The value diff on 4368** (`print_ranges … run1963 4368 4368 --rec ammo:10`): ammo record 10, `2/82`'s round,
  left `launch` (12024, 23544) at `sz` 0 in ours, the figure's square; theirs is (12034, 23521) at −2. Ours now
  reads theirs on every field of the record: `angle` −1886781440, `v1z` 1107189215, `dx` 1130698831. The 4679 parting
  was the same key: ammo record 0's `sz` 0 against −2, `total_time` 8 against 9, and units record 2's `damage` 42
  against 31 one frame later. `print_ranges` over 4366..4370 finds no range.
- **The seam walk** (`the_tenth_held_out_walks_list_the_seams_they_enter`, `--features seam-count`): the fallback's
  tenth goes from `[(56, 42)]` to `[]`, so the fallback fires on none of the ten batteries' walks. Row 56 enters 7
  hooks, all on or before its end.
- **The line:** `HELD_OUT_TENTH_LINE` (3, 8) → (4, 8). Rows 76, 96, 136 and 156 stand as pinned.

**What is not established.** The keys rest on `init_position` run on run1579's packet, not on a stored row of the
Brig's own. Row 56's rounds and the record diffs on 4368 and 4679 agree with them. A heading no
dumped round took is backed by the sweep alone.

## 19.5 Row 156: the merchant reads the good's own `ever_seen` byte (item 4996)

DECISIONS 171 §4; run1964. **Row 156 is whole: 12 of 12 lines on 12,668 of 12,668 states, to the original's end
12,667** (as found: walls alone; units and leaders first on 1375). How it was established, and what backs it:

- **Not an append, by a diff.** The booking read leader 1's `new_rares` as two rares entered in two orders. Leader
  record 1 on 1374 (`print_ranges … run1964 1374 1375 --rec leaders:1`) reads `[16, 20, 15]` on both sides. On 1375
  ours reads `[16, 15, 20]` and theirs stays `[16, 20, 15]`. Nothing was appended on 1375. The list's one reorderer is
  `Unit::think_merchant@005f4740`'s take-and-requeue (`SimpleArray<int>::remove`, then the add at the end). The
  probe (`RON_PROBE_RARES`, reverted whole) shows how the list was built. 16 came from leader 2's sight before frame
  0, 20 from leader 2's sight on 1348 (`reveal_fog`'s rare arm), 15 from leader 1's border pass on 1350. Leaders 1
  and 2 are allies, so `Leader::new_rare` lists each find for both.
- **The direction.** Who=1's unit slot 2 is the merchant (`TypeIndex` 62, land). Its `MOVE_TO` on 1375 goes to
  (31128, 3480) in theirs: good 15, cell (40, 4), requeued in place at the tail. In ours it goes to (28056, 31896):
  good 20, cell (36, 41), moved to the tail.
- **The rule.** The scan scores 200, 190 and 180 down the list. Its gate is `GoodData::ever_seen & (1 << who)`
  (`+0x20`), the good's own byte. `reveal_fog` and `compute_reg_territory` set only the finder's bit there, so 16 and
  20 carry bit 2 and 15 carries bit 1. The goods line, `ever_seen` with it, agrees to 2018 on this row, so the byte is
  the original's on both sides on 1375. The original refuses 16 and 20 and takes 15 at 180. Ours ORed the byte with a
  fog read (`was_really_seen_fog`, masked with the ally mask). That is `docs/MERCHANT.md` §6.1's stated substitution,
  which said "a rare an ally saw and this leader never did passes here and would be refused there". This row is the
  first capture where that happens. So ours admitted 20 at 190. `think_merchant` now reads the byte alone
  (`Sim::good_seen_bit`).
- **The value diff on 1375.** Leader record 1's `new_rares` is `[16, 20, 15]` on both sides, and the merchant's
  `order.move` and `orders_x/y` agree. `print_ranges … run1964 1373 1380` finds 0 ranges. `score_recording` against
  run1957 puts all twelve lines whole to 12,667. The later partings (guys 1377 through ammo 10982, goods 2019 with
  them) were all downstream of this merchant.
- **The killer and the mutation.** `a_good_only_an_ally_has_seen_is_refused`
  (`crates/sim/src/units/think/merchant/tests.rs`) is red on the base. With the fog OR put back through
  `tools/mutate.py`, the `merchant` filter fails on that test alone: held.
- **The line:** `HELD_OUT_TENTH_LINE` (4, 8) → (5, 8) on this branch's base, (5, 8) → (6, 8) merged with item 4990's
  row 76. Rows 96 and 136 stand as pinned (the tenth's score test, 324 s before the merge).

**What is not established.** `Leader::plan_strategy@006b9620:337`, the census's step 9, also sets a leader's bit on a
listed good when the good's cell reads seen against the leader's mask (`+0x6929`, read not decided). It is not
modelled (`docs/CHECKSUM.md` §13). Outside an alliance it repeats the footprint arms' bit. In an alliance it is the
one writer that can give this leader its bit on an ally's find, and from then on the original's merchant would
accept the good where ours keeps refusing it. No dump on this row shows it within 12,667 (the goods line is whole).

## 19.6 Row 96 from 2489: the Chinese Town's remask (item 4997, first act)

**The value diff, on state 2489** (run1966's packet at logger frame 2489, the original's fifteen walks on it by
`tools/recomp/checksum.py --stream`: world 3104704521, the take's own sum; ours' line written out at the solve):
the line is 314,273 bytes on both sides and two bytes part, together the solve's `Δa` 33.

| range | record | field | ours | theirs |
|---|---|---|---|---|
| 721 | cell 697, (37, 11) | `bad` (byte 18) | 15 | 16 |
| 3624 | tile 10708, (148, 44) | `mask` | `0x4107` | `0x6107` |

**The direction: theirs acted.** On tick 2488 the original sets `BAD_PATH` (`0x2000`) on one blocked footprint tile,
and `World::set_bad_path`'s count rule moves its cell's `bad` with it. Ours wrote nothing there. **None of the solve's
four one-byte fits is the byte** (the line is longer than the modulus, so each `Δb` class holds about five places).

**The event on the tick.** Ours sets `CITY_RADIUS` on 398 new tiles, one circle at tile (152, 48), radius 24: a city
activating, and tile (148, 44) is inside it. No radius or centre shift fits the sums.

**The writers of `0x2000`**, by store in the export: `World::set_blocked_at@006b4900` (its own clear on a block, its
eight neighbours set; the tile itself on an unblock with blocked neighbours), `World::set_bad_path@006b4610` and
`Docks::remask_docks@00740c90` (ocean only), `World::adjust_for_blocking@006b3230` (setup only). The unit-side
functions that touch `+0x138` test the bit and store none. The callers of `set_blocked_at` mid-game are
`BuildType::mask_me@006312a0`, the goods, the mountains, cliffs, `TerrainGroup` tiles, siege pack and unpack, and
`Unit::close`.

**The term, by reading: `Build::activate@00623e20`'s Chinese arm** (`:131`–`:151`). A city of a leader with tribe
bonus `0xe`, not captured, with `chinese_large_cities` set and not the Forbidden City, takes type `0x19f` (the Town)
and `Wall::mask_me(1, REGEN_NONE)`. That re-runs the footprint's `set_blocked_at(…, 1)`, which re-sets each re-blocked
tile's neighbours' `BAD_PATH`. Ours' arm (`crates/sim/src/cities/activate.rs`, `activate_head_steps`) converts the type
and calls `SimHead::mask_me`, which is empty under the SEAM "the city arm's `mask_city` masks the converted centre".
`mask_city` is idempotent, but the footprint's re-block is not: a tile the placement left last in its block order
(no later blocked neighbour, so no `BAD_PATH`) takes it from a Town tile re-blocked after it.

**Not established.** That the city on (152, 48) is a Chinese leader's and took this arm (players' tribes 4, 15 and
11 on the run's lobby; the bonus is the nation table's index 14). `mask_me`'s footprint order and the Town's mask
against the Village's, which decide which tile gains the bit. ~~The build: `SimHead::mask_me` as `BuildType::mask_me`'s
`set_blocked_at` pass over the Town's footprint, red first on row 96's 2489.~~ Built by item 5188 (§70) as
`Sim::mask_building(b, true)`, when the city arm's `mask_city` it leaned on was removed.

**The event is the Town's upgrade, not the Chinese arm** (item 5000). No leader of row 96 is Chinese (ours'
`Nation::chinese` is false on all three seats). The city on (152, 48) is who=1's `1/2012`, a Village on 2488 and a
Town on 2489: `City::check_upgrade@00738b20` re-types it (`+0x80(0x19f, 0)`) and calls `Wall::mask_me(1,
REGEN_NONE)` (`:58`–`:65`), the whole of `BuildType::mask_me@006312a0` on the new type: the footprint walk's
`set_blocked_at` over the Town's template, then `mask_city` with the larger radius (the 398 new `CITY_RADIUS` tiles),
and `REGEN_NONE` returns ahead of `place_roads`. Ours' `SimUpgrade::mask_city` (`crates/sim/src/cities/city_views.rs`)
laid the circle alone. Built, it is [`Sim::mask_building`]`(b, true)` on the re-typed building, which carries the
footprint walk, the road arms and `mask_city` with the city's own radius, and no `place_roads`.

| state | record | field | ours before | ours now | theirs |
|---|---|---|---|---|---|
| 2489 | tile 10708, (148, 44) | `mask` | `0x4107` | `0x6107` | `0x6107` |
| 2489 | cell 697, (37, 11) | `bad` | 15 | 16 | 16 |

The killer is `rondata::diff::held_out::tests::row_96_s_town_upgrade_remasks_its_footprint` (the type on 2488 and
2489, no Chinese seat, the two values on 2489); the mutation back to the circle alone turns it red on `(0x4107, 15)`.
*Diff-backed* by run1966's packet. `Build::activate`'s Chinese arm calls the same `Wall::mask_me(1, REGEN_NONE)` and
ours' `SimHead::mask_me` is still empty: no diff of this item reaches it (5000a).

**The score.** Row 96's world line agrees 2,489 → 5,345 states (`SCORES_TENTH[4].moved`); the row's first parting
moves 2489 (world) → 3604 (ammo, the line that already parted there as found). No other battery's row moved under
the build (every `…_held_out_games_score_as_pinned`, item 5000's run). The tenth stays 6 of 8 whole.

**From 3604: the Bomber's node 0, a unit out at 35°** (item 5001). run1954 holds sums only, and the solve's fourteen
two-byte fits name nothing: two adjacent bytes can almost always absorb a `(Δa, Δb)` pair. Ours' round on 3604 is
the line's one record: who=1's (Japanese) Bomber `1/105` (unitrules 254, `TypeIndex` 304, air) drops a `CHAR_ATTACK2`
bomb from node 0 at who=2's building `2/2030`. It leaves through `crate::data::launch`'s piece-254 rows, never the
fallback (`held_seams::FALLBACK` reads none on the tenth). **run1968**, a packet at logger frame 3604 with the
original's walks on it (`checksum.py --stream`, ammo 2096040919, theirs' sum), shows record 0 whole beside ours:

| state | record | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 3604 | ammo 0 (`1/105`'s bomb, `gpiece` 60178, slot 0) | `launch_y` | 28724 | 28723 | 28723 |
| ″ | ″ | `land_y` | 28881 | 28880 | 28880 |

The other 24 fields agree, `launch_x` 10234, `sz` 1624, `angle` −1723203584 and `total_time` 17 among them. **The
direction: ours acted.** The bay's row put the bomb one unit south. Piece 254's rows were the centres of the regions
run235's 49 bombs admit (`docs/ORDERS.md` §35.2). `sweep_keys.py` on run1968's packet sweeps all ten keys at 361
headings, and `fit_bay.py` says run235's `(−71_064, 67_455)` reproduces 308 of them on node 0 and `(67_610, −16_464)`
341 on node 1. The 3604 release faces 35°, where node 0 is `(19, 96)` against the original's `(19, 95)`. The
node-1 bomb ours drops on 3605 is `(−45, −52)` against `(−46, −52)` at the same heading. The regions every heading
admits are 878 points (node 0) and 191 (node 1), each key of a node the same sweep. Their centroids are the rows now:
node 0 `(−70_896, 67_418)`, node 1 `(67_650, −16_399)`, `dz` −19 on both. The ten keys reproduce 3,610 of 3,610
headings, and `run235_s_bombs_are_the_original_s_record_for_record` still holds.

The killers: `sim::data::launch::tests::the_tenth_s_bomber_leaves_its_two_nodes` (six headings a node on all ten
keys, 35° among them) and `the_tenth_s_bomber_keys_agree_at_every_heading` (`$RON_BAY_SWEEPS_5001`,
`~/ron-data/lab-experiments/2026-12-02-item-5001/sweeps-run1968/`). Seen red on the old rows: 365 headings off, 5 ×
53 + 5 × 20. *Diff-backed* by run1968's packet on 3604.

**The score.** Row 96's ammo line agrees 7,289 → 7,397 states, its own first parting 3604 → 5351; the row's first
parting moves 3604 (ammo) → 5344 (units and groups, both first there as found). No other battery's row moved under
the build. The tenth stays 6 of 8 whole.

**From 5344: a computer's caravan with no partner walks to the next city** (item 5002). run1969 takes row 96's file
to 5,600 with units' and groups' ranges (`RNG_MASK=0x21`); `print_ranges … 5343 5344` reads 5343 whole and 24 ranges
apart on 5344, every one who=1's Caravan `1/87` (`TY` 9, `TypeIndex` 59, land) at (23750, 5389) or group record 66.
On 5343 both sides hold it on a fresh, partnerless `TRADE_ROUTE` (home 0, no far city): its route ended on 5342.

| state | record | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 5344 | units 87 (`1/87`) | `group`, `form_mod` | −1, −1 | 66, 50 | 66, 50 |
| ″ | ″ | `orders_x`, `orders_y` | 23750, 5389 | 29784, 8952 | 29784, 8952 |
| ″ | ″ | orders, `path.length` | none, 0 | one `MOVE_TO` (`AttackToOrder::walk_data`), 9 | the same |
| ″ | groups 66 | `num`, `who`, `ox`, `oy`, `stamp` | 0, 0, 0, 0, 5280 | 1, 1, 29784, 8952, 5343 | theirs' |

**The direction: theirs acted.** `Unit::do_trade@005ed270` finds no partner on tick 5343 (`local_40 < 0`), sets
`idle` 99 and kills the order (`:254`–`:255`), as ours did. Ours returned there. Theirs goes on (`:256`–`:272`):
under `unit_masks & 0x40000` it takes the city after the home in the home's owner's list — `param_1` is the home
building's `+0x72` (`:127`), `local_18` the order's `+0xc` (`:121`) — and, when that slot is below the owner's
`num_cities` (`+0x408`) and alive (`flags & 1`), calls `go_to_city(idx + 1, owner, 1)`: `go_to(x, y, MOVE_TO,
0x240, 0)` to that city's building when it is farther than `0x480`. `docs/AI.md` §85.6 listed this tail as unreached.
Built: `Sim::trade_no_partner_tail` (`crates/sim/src/economy/caravan.rs`) through `think_attack`'s own
`Sim::go_to_city`, which now takes the order kind. `print_ranges … 5343 5600` on the build reads **0 ranges**.

The killer: `rondata::diff::held_out::tests::row_96_s_caravan_with_no_partner_walks_to_the_next_city` (the
`TRADE_ROUTE` on 5343; the `MOVE_TO`, (29784, 8952), group 66 and the 9-node path on 5344). `tools/mutate.py`
dropping the tail's call: `mutation: held — zsh exited 101`. *Diff-backed* by run1969's ranges.

**The score.** Row 96's units line agrees 5,344 → 6,244 states and groups 5,344 → 6,817; the row's first parting
moves 5344 (units, groups) → 6244 (units). Deaths (10,158 → 9,238) and items (16,140 → 7,043) now part behind it,
and ours' walk holds `game_over` from 19628. No other battery's row moved under the build. The tenth stays 6 of 8
whole.

**From 6244: a Bomber's tie goes to the nearer cell** (item 5003). run1970 takes row 96's file to 6,494 with units'
and guys' ranges (`RNG_MASK=0x41`). `print_ranges … 6243 6245` reads 6243 whole. On 6244 two ranges part, both on
who=1's Bomber `1/109` (`TY` 254, `TypeIndex` 304, air), which is on air patrol at (25827, 4916). On 6245 its
flight follows.

| state | record | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 6244 | units 109 (`1/109`) | `order.target` `ox`, `uid` | 2023, 214 | 2032, 215 | 2032, 215 |
| ″ | ″ | `order.strafe` x | 24960 | 26688 | 26688 |
| 6245 | ″ | `path[k]` `to_x`, `to_y` | 24960, 6528 | 26688, 5952 | theirs' |

**The direction: both sides acted, and the choice parts.** On tick 6243 the patrol's sixteen-frame search
(`do_air_patrol@005ea620`, §34.7 of `docs/ORDERS.md`) asks `find_new_bomber_target@005eb960` round the plane (the
`0x40000` arm). Ours' candidates within `BOMBER_RESPOND_RANGE · 0xc0` (2304) are who=2's buildings uid 214 at
(24960, 6528), with `compare_target` 185 at distance 1845, and uid 215 at (26688, 5952), with 148 at 1393. Both
score 18 (`185 / (1845 / 192 + 1)` and `148 / (1393 / 192 + 1)`); uid 213 fails `valid_target`. The function keeps
a later candidate only when `local_c < score`, strictly. It walks the array `Objects::find_builds(at,
SEARCH_ENEMY, who, range, 0, FILTER_ALL)` leaves (`5eba8e`'s loop over `objects +0x214`, length `+0x208`), and
with this ring under `num_def_builds` that is the circle walk: the nearer cell first, then each cell's chain. Theirs
reaches uid 215 first and keeps it. Ours walked by building slot, reached uid 214 first, and kept that.
Built: `find_new_bomber_target` walks `find_builds_steps` over `SimFindBuilds::enemy` (`SEARCH_ENEMY` is
`Search::valid_search@0067daa0`'s case 3). `print_ranges … 0 6494` on the build reads **0 ranges**.

The killer: `rondata::diff::held_out::tests::row_96_s_bomber_breaks_a_tie_by_the_circle_walk` (the strafe on uid
215 at (26688, 5952) on 6244). `tools/mutate.py` putting back the building-order walk: `mutation: held — zsh exited
101`. *Diff-backed* by run1970's ranges. **Not established**: the list walk's arm (a ring past `num_def_builds`)
under `SEARCH_ENEMY`, which no bomber's range reaches; it takes every player with a live building.

**The score.** Row 96's units line agrees on 6,244 → 12,917 states, and guys on 6,245 → 12,993. Every other line's
first parting moves past 12,991, items to 20,984. The row's first parting moves 6244 (units) → 9361 (units). **Ours'
walk no longer holds `game_over`** (19628 → none). No other battery's row moved under the build. The tenth stays 6
of 8 whole.

**From 9361: a strafe on a number handed on** (item 5004). run1971 takes row 96's file to 9,611 with units' ranges
alone (`RNG_MASK=0x01`). `print_ranges … 9359 9362` reads 9360 whole. On 9361 six ranges part, one on each of six of
who=1's planes (records 3, 4, 88, 103, 136 and 169; `TypeIndex` 293, `TY` 243, air). All six are flying home
(`returning` 1) on a `STRAFE` whose target is who=2's building number 2015, uid 188. That building has been dead
since before 9340 on both sides.

| state | record | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 9361 | units 3 (`1/3`), 4, 88, 103, 136, 169 | `order.target` `ox`, `whom` (`uid`) | 2015, 2 (188) | −1, −1 (188) | −1, −1 (188) |

**The direction: theirs acted, on a reused number.** `Unit::work@0060d180:319` compares the action's target `uid`
(`+0x10`) with the `+0x30` of the object now holding `objects[whom][ox]`. A dead building keeps its uid until
`Objects::find_free` hands its number to the next one, and on 9360 number 2015 goes to a later building of who=2. On
the mismatch an action of type `0x10` takes the first arm (`:323`–`:332`): the strafe order's (vslot `+0x88`) `ox`
and `whom` are written −1, its `uid` stays, `returning` (`+0x3c`) is set to 1, and `work` jumps to `LAB_0060d8d8` and
**carries on**. Unlike the attack's arm, it does not ask whether the action is the current order, and it does not
return. `docs/ORDERS.md` §22.5 listed this arm as unbuilt. Ours held a handle to the dead building and printed its
number. Built: `Sim::work`'s strafe arm (`crates/sim/src/orders/think.rs`) asks `object_holding(whom, ox)` and, on
another uid, clears the target, keeps the uid in `StrafeOrder::cleared_uid` (which the units walk prints), and sets
`returning`. `print_ranges … 9355 9611` on the build reads **0 ranges**.

The killer: `rondata::diff::held_out::tests::row_96_s_strafe_on_a_reused_number_is_cleared` (`1/3`'s strafe on
9361 holds no target, `cleared_uid` 188 and `returning`). *Diff-backed* by run1971's ranges. **Not established**:
the action's vslot `+0x20` test ahead of the uid test, taken as true for every strafe; a strafe on a unit whose
number is handed on, which takes the same arm and is not reached by any capture.

**The score.** Row 96's units line agrees on 12,917 → 12,992 states. The row's first parting moves 9361 (units) →
12992 (units, groups); every line now parts at 12,992 or later.

## 19.6.1 Row 96 from 12992: army 0's retarget forms in ours alone (item 5005, first act)

Nothing built. run1972 takes row
96's file to 13,242 with units' and groups' ranges (`RNG_MASK=0x21`). `print_ranges … 12991 12993` reads 12991
whole. On 12992, 1,154 unit ranges and four group ranges part, all on group record 64 and its members (who=1's
army 0 in ours). Group record 65 (army 1) moves the same way on both sides.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 12992 | groups 64 | `form`, `ox`, `oy`, `o_dist`, `order_num`, `form_num` | 0, 19004, 4956, 239, 55, 52 | −1, 21703, 17334, 0, 53, 61 |
| 12992 | units 7 (`1/7`, type 102) | `orders_x`, `orders_y`; `path.length`; `unit_masks` | 18600, 6552; 22; `0x40000` | 22606, 17760; 0; `0x40002` |
| 12992 | units 9 (`1/9`, type 139) | `orders_x`, `orders_y`; `orders.count` | 18120, 4008; 1 | 22392, 15864; 12 |

Theirs' group 64 is the state before, unchanged: the solve's `revert fits: [(64, 0)]`. The members keep their
orders where they stand, and `unit_masks & 2` (`mirror`) stays set.

**Both sides draw the same on 12991.** Theirs (`report.py … draws 12991`) and ours (`trace.phase_marks`) each make
21 draws in `Army::find_target` under `Army::do_marching`, in one order, seed for seed: nine at `+0x7df`, three at
`+0x167b`, nine at `+0x7df`. Ours enters `do_marching` off its 256-frame cadence on 12991 for armies 0 and 1, both
holding no target and status 2. Both find who=1's own building 127 (`1/2000`, (26208, 3168)), with `pos` (26208,
3936). Army 0 takes `find_muster_spot`'s friend arm (`006f5cc0:103`–`114`): an element is damaged and under
attack, and a combat unit is found near it. That sets muster (24, 6), `+0x2c` (`hurry`) 1 and returns 1, so
`do_forming` issues `action_move_to(ATTACK_TO)`. Army 1 (muster (40, 11)) forms on both sides.

**The direction: ours acted.** Theirs makes the same draws and sends army 0's group no order. The listing allows
four arms that do so with no draw: `find_target` finds nothing (status 8); `find_muster_spot` answers 0 and
`find_target` closes the army (`006f69b0:1112`–`1117`); `do_forming`'s `is_engaged` (normalize first, then the
quarter of members attacking within `0xc00` of `+0x38`); or the difficulty-0 arm's `Group` raid. No dump prints an
army, so the next act is **a packet at `RON_STATE_FRAME=12990`, with `step4.py` on `Army::process` for army 0
watching `+0x2c`, `+0x30`, `+0x48` and the status**. *Diff-backed*: the parting and the equal draws.
~~**Not established**: which of the four arms theirs takes.~~ None of the four: answered by item 5006 below.

**Item 5006: the arm is `do_forming`'s siege test, and the building is a tower.** run1973 is a packet at logger
frame 12991, the state entering the deciding tick: the block that first prints the parting is 12992, so EMULATOR
§8's N−1 rule names 12991. The brief's 12990 would have left tick 12990 to emulate. Theirs' 21 draws on 12991 sit
under `Ammo::inc_time` (a shell's `dirt_splash`, then `do_damage` → `Armies::emergency@006f3250(1)`). That clears every
army's target and calls `Army::process(army, 1)`, as ours' `armies_emergency` does. `step4.py --entry 6f3b00 --then
65dce0 --then 65db70` (the tick's three halves, with item 4836's pokes and item 4231's TLS pokes) reaches the
emergency from `0064bc17` and runs army 0 (`0x16e7b0dc`) as ours does: `find_target` → `find_muster_spot(2000, 1, 0)`
(the friend arm, muster (24, 6), `hurry` 1) → `do_forming`. There the two sides part:

| call | ours | theirs (run1973, `step4.py`) |
|---|---|---|
| `find_building(19004, 4956, SEARCH_ENEMY, 1, 0x300, 0x200, FILTER_COMBAT)` (`006f4507`) | none (the stand-in) | `0x7e5`, who=2's tower `2/2021` |
| `count(COUNT_SIEGE)` | 3 | 3 |
| the arm | `action_move_to` on group 64 | `action_siege_attack_to` (sub-group 3, anchor `1/108`, the area test passes at `70de76`) |
| group 64 (`+0x10`, `+0x18`, `+0x1c`, `+0x2c`) | 0, 19004, 4956, 55 | −1, 21703, 17334, 53, unchanged |

`2/2021` is ours' building 158: `attack` 120, `garrison_max` 5, at (19008, 5184), cell (24, 6), 228 units from the
point, alive, finished, `health` 1477. Ours' stand-in asked `garrison_max & 0x10000` within one cell, which is item 4919's
reading of `valid_filter`'s `0067debf`. The listing puts that test in the unit arm: it reads `0xc0aec0`, the units
table, after vslot `+0x1c` has answered 0. A building answers 1 and takes `0067de6d`–`0067debc`: refuse a city (`+8 &
0x20`, `67de77`), refuse an unfinished one (vslot `+0x4c`), keep `attack` (`+0x1e8`) non-zero, and answer `hits_left`
(vslot `+0x114`). Row 138's `2/2029` is a city, refused at `67de77`, so it stands as before. **Built**:
`army_enemy_combat_building_near` is `find_enemy_combat_building(who, p, 0x300)` (item 4672's port of the same search,
the muster's at `0x1200`). Row 96 is whole to 24,000: every line 12,992 → 24,001 at most, the first parting 12992 →
none, and the tenth is 8 of 8 whole. Test: `an_enemy_tower_is_a_combat_building_and_an_enemy_city_is_not`. Two
mutations put the stand-in's predicate back: the test fails, and row 96 parts on 12992 with the base's own sums.
*Diff-backed*: row 96's 24,001 states (`SCORES_TENTH[4]`). *Read and emulated*: the arm, by `step4.py` on run1973's
packet, and the filter's arms off the listing.

## 19.7 Row 136 from 22561: who=2's Tower in another city

Item 4994; DECISIONS 170 §2, §5, 171 §4. Item 4973 took the row 12001 → 22561: units, builds, guys and world part on
22561, leaders 22567, groups 22726, cities 22751. The solve on 22561 fits no single byte on units or world, and a
ranges take to the end is refused on the disk, so the first act is a packet (`docs/RUNS.md`, run1965 and run1965b).

**The draws agree through the parting tick.** Our game seed is `0x0ccb24c0` entering 22560 and `0x61b23262` entering
22561, theirs' seed before each frame's first draw in run1965's trace. Theirs' draws on trace frame 22560 are
`Leader::use_market` 2, `Leader::produce_building+0x1805` under the head's `make_this` (`make_stuff+0xf6`) 2, the
head's expiry `make_stuff+0x221` 3, `produce_building+0x1805` under a slot's `make_this` (`make_stuff+0x45a`) 4, that
slot's expiry `make_stuff+0x63d` 3, then `Animal::think_bird`. The parting costs no draw.

**The packet on 22561** (run1965b, logger frame 22561; `checksum.py`'s stream against our walk with `sim.frame ==
22561`, step P's comparison, `docs/CHECKSUM.md` §23.3): groups, leaders, cities, items and goods agree range for range,
and walls, ammo and deaths are empty. Units part on 1,015 ranges (theirs 3,369, ours 3,367), builds on 7, guys on 3,
world on 4. **Every parted record leads to one birth on that tick: who=2's Tower `2/2031`** (make-list `t` 439,
`Tower`; slot 2, `city` 2, `cat` 8 in our list on 22560; the head is a Stable, `t` 428):

| record | field | ours | theirs |
|---|---|---|---|
| builds 2031 | `who..y_internal` (x, y, z) | (9600, 34944), 585 | (5760, 28800), 643 |
| builds 2031 | `gather_down..infiltrate2`, `city` (`+0x72`) | 1 | 0 |
| builds 2025 (Senate) / 2026 (Lumbermill) | `city_down` (`+0x74`) | 2025 → 2031, 2026 → −1 | 2025 → −1, 2026 → 2031 |
| world cells 2227 / 2712 | `cell[8..10]`, the building on the cell | 2712 holds 2031 | 2227 holds 2031 |
| builds 2031 | `job_counter..demolition`, byte 26 | 5 | 4 |
| units 2/12 (the builder) | `who..y_internal`, orders, path | (8712, 31320), no path | (8698, 31300), a path of 3 |
| units 2/1, guys 1 | `z` | 582 | 594, beside theirs' foundation |

So `produce_building(Tower, …)` on the slot-2 arm picks a site in the Lumbermill's city in the original, and in the
Senate's in ours (our city slot 4; the slot names city 2). The builds records 2001 and 2021's `gather_down` (12 against
29, 41 against 49) part on the same tick and are not read here. **The draws agree, so the spiral's pick differs on a
term that draws nothing**: the anchor `near` the slot's city lends, the circle's radius, or a score. Which one is not
read.

~~**What is not established.** Which of `produce_building`'s inputs differs.~~ Answered by item 4999 below: the
near-Tower eighth's search.

**The near-Tower eighth finds a built Tower by its cell** (item 4999; run1967, a packet at logger frame 22560).
`step4.py --entry 6e1400 --this e48168 --args 439,2000,1`, hooked at the compare `006e23e7`, puts theirs' scores beside
our spiral's for the same call: who=2's Tower (`t` 439), the anchor the slot's city lends (object 2000 at (6240,
30048), cell (8, 39)), rings 7, the spiral to `circle_radius[7]` = 185. Both keep (7, 37) at 100252 from the fifth
compare. The lists differ on the eighth: at (12, 45) theirs scores 12753, ours 100253, and ours took it on `val`'s
one point. Theirs also takes the eighth at (9, 42), (8, 43), (8, 45), (9, 46) and (11, 46).

`produce_building` asks, at `006e226e`, `ObjectsData::find_building(cell·0x300 + 0x180, SEARCH 0, −1, 0x600, 0,
FILTER_TYPE, 0x1b7, 0)`. A range of `0x600` takes `find_building@0065d260`'s circle arm, ring `(0x600 + 0x2ff) /
0x300` = 2. It walks the chains of the cells within `vector_dist` 2, every player's, each object alive (vslot `0xc`)
and built (`0x4c`). The type arm (`67dbc3`) asks `is(0x1b7, 1)`, and a building type's strict `is`
(`init_is_list@00661dd0`, slot `0xf4` = `0x661ae0`) answers its own type id alone, so a Keep upgraded from a Tower
is not found. Its `0x600` is compared with a `vector_dist` of the tile deltas (`0065d46b`–`0065d4c8`), so inside
the circle it never binds. Ours asked for a live Tower within `0x600` units of the cell's centre: the type was
right, the reach and the built bit were not. A first build took the lineage and parted the Mongol pair on 2394.

Built (`Sim::tower_near`, `crates/sim/src/ai/ai_place.rs`), every score the call compares is theirs. Our
twelve lines on 22561 agree with run1965b's stream range for range: units 3,369, builds 2,836, guys 998, world 7,653.
**Row 136 is whole on all twelve lines to 24,000.**

| record | field | ours before | theirs | ours built |
|---|---|---|---|---|
| builds 2031 | (x, y), z | (9600, 34944), 585 | (5760, 28800), 643 | as theirs |
| builds 2031 | `city` (`+0x72`) | 1 | 0 | 0 |

~~**What is not established.** Theirs scores (11, 34) at 16255 and ours refuses it before the score (parked 4999a).
It cannot move this pick, and the refusing gate is not read.~~ Answered by item 5008 (§22): both sides score it on
the packet; ours' list was taken after the head's Stable took the cell, theirs' before.

## 20. Parity held out, eleventh: rows 1 to 141, declared as the tenth with a human who builds (item 4998)

**The rule** (DECISIONS 171 §5, 172 §3): rows 1, 21, …, 141 of the order `Start:` counts, a residue no battery has
used, with the tenth's seats, team and length (§19): each file closes on 24,000 (`ELEVENTH_FRAMES`), thirty-nine
rounds to 23,400, the nineteen kinds twice. **The one change is the human**: each round it also places a building,
queues a unit and researches, which none of the nineteen kinds does and most of a person's game is (171 §5; step
4's `build` and `queue_up`, run1561). Its rule is `building_rule` and its orders `building_orders`
(`crates/rondata/src/diff/held_out.rs`), read off each row's built start, not walked, on a copy where every
research an earlier round named is granted (`Sim::gain_tech`), so a round reads the panel a person whose research
landed would see. The halls are slot 0's live buildings on the start, by object number. Round `r`, on `600 r +`
6, 8 and 10, after the kinds' `+ 2` and `+ 4`:

- **The build**: §9's builder grouped and sent to place (`build`, the site's two corners the one point, `queued`
  2, as §9's Farm) the `(r − 1)`-th building type available to slot 0 (`type_avail` 4), wrapping, or the next
  after it that has a site: the tile centre nearest the capital within 24 tiles that our placement check calls
  clear and that stands 5 tiles on either axis from §9's Farm and every earlier round's site.
- **The train**: the hall grouped and one unit queued (`queue_up`, num 1): of every unit type besides the
  Citizen (the round's own queue) that is available and a hall queues (`queue_here`), by hall and then type, the
  `(r − 1)`-th, wrapping.
- **The research**: the hall grouped and the technology queued, as the attacked script's Art of War is: the
  first technology (`TypeIndex` `0x220` to `0x275`) available, neither held nor being researched, that a hall
  queues, by hall and then type; granted on the copy after the round. **A technology's tree id is its
  `TypeIndex` less one** (`load.rs`'s table): the rule works in tree ids and writes `TypeIndex`.

Nothing is filtered at play: a site taken by the round's time, a price past the stock, a wonder another nation
holds, a hall gone, is part of the test.

**The seats.** The tenth's additions, tribes 20, 21, 22, 23, 11, 17, 17 and 0, and its alternating teams, but for
**row 101, which adds no seat**: its own lobby holds three (William the Conqueror, tribe 11, and Emperor Huayna
Capac, tribe 2), the most `MAP_SIZE 2` holds, so its two computers take team 1 alone, as the seventh's row 108 did
(`NO_SEAT`). No added nation is already seated on its row; row 1's human is tribe 11, the page's own.

| row | first capture | `MAP_STYLE` | `DIFFICULTY` | ages | unit `0` (and slot 1's) | crew | builds | trains | researches |
|---|---|---|---|---|---|---|---|---|---|
| 1 | run1 | 14 | 0 | 0..7 | Scout, TI 69 | 4 | 39 | none | 39 |
| 21 | run1124 | 17 | 0 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 41 | run1205 | 18 | 5 | 0..1 | Scout, TI 69 | 12 | 39 | 39 | 29 |
| 61 | run1286 | 18 | 5 | 3..3 | Explorer, TI 71 | 12 | 39 | 39 | 28 |
| 81 | run1363 | 14 | 5 | 4..4 | Explorer, TI 71 | 12 | 39 | 39 | 28 |
| 101 | run1412 | 7 | 0 | 3..3 | Explorer, TI 71 | 12 | 39 | 39 | 28 |
| 121 | run347 | 14 | 5 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 141 | run955 | 18 | 1 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |

The crew are Citizens (TI 50); the camp is `0/2001` (building type 4) on every row. **What the rule names, read
off the eight starts**: every round places a building, of seventeen to twenty-three types a row: Farms,
Woodcutters, Mines, Temples, Smelters, Granaries, Lumber Mills, a Senate, a second city, a Town on the later
starts, Barracks once the Art of War is granted, Towers, a Dock, and the wonders the age offers. The train is the
Market's, `0/2006`, Caravan (TI 59) and Merchant (TI 61) round about; **row 1's start has no Market and queues no
unit**. The research is the Library's, `0/2005`, its lines and ages in order; a later-age start held to its age
(61, 81, 101) and row 41 (ages 0..1) run out at 28 and 29.

**The declaration is item 4998's first commit**: `HELD_OUT_ELEVENTH`, `HELD_OUT_ELEVENTH_SEATS` and
`HELD_OUT_ELEVENTH_HUMANS`, held by `the_eleventh_held_out_eight_are_the_rows_the_rule_names_seated_and_building`;
the orders by `the_eleventh_s_orders_are_the_tenth_s_and_a_build_a_train_and_a_research_a_round` (the tenth's
packages in order, and beside them only the round's three, each minted). The battery `ELEVENTH` is `run1974 + k`,
off `SPENT`, on `BATTERIES`, with its seam walk and an empty `FALLBACK` row. No `item4998-*` file existed before
it. Its rows are taken sums alone, one game at a time, each waited on, and all eight pinned as found before a leaf
is built off one (DECISIONS 170 §4).

**As found** (items 4998 and 5013; `SCORES_ELEVENTH`, each row its run's `docs/RUNS.md` section). The frame a
row first parts on, and the round it sits beside, is a booking's frame, not a reading: no row is read until all
eight are pinned and minted (170 §4).

| row | run | start age | lines whole | first parting |
|---|---|---|---|---|
| 1 | run1974 | 0 | 11 | builds 15603 (22,801 agree), after round 26's kind, before its build |
| 21 | run1975 | 0 | 12 | **whole, 24,001 of 24,001** |
| 41 | run1976 | 0 (ages 0..1) | 2 (walls, items) | units and guys 4309, 99 states after round 7's research; world 6915 … deaths 7035 |
| 61 | run1977 | 3 | 10, to the original's end on 5176 | units and guys 3938 (4,021 of 5,177 agree), 328 states after round 6's research |
| 81 | run1978 | 4 | 1 (walls) | groups 3826, 216 states after round 6's research; world 5524 … items 5934; ours holds `game_over` from 22648 |
| 101 | run1979 | 3 | 9 | leaders 15729 (15,729 agree), 119 states after round 26's research; builds and world 18685 |
| 121 | run1980 | 0 | 12 | **whole, 24,001 of 24,001** |
| 141 | run1981 | 0 | 12 | **whole, 24,001 of 24,001** |

**Three of eight whole** (`HELD_OUT_ELEVENTH_LINE` (3, 8)), all three first-age starts that run the ages 0..7
(21, 121, 141); none of the four later-age starts is whole. Row 61's original ends the game on 5176; row 81's
ours holds `game_over` from 22648 while theirs plays on.

## 20.1 Row 1: a City's rally snaps across `find_building`'s ring (item 5014)

**The parting.** Run1974's builds line parts on state 15603 and stays parted by one constant sum: Δa 57,
Δb 60843 (theirs less ours) on 15603 and again on 15605. `tools/adler_solve.py` finds no one-byte fit and no
range revert. The nine `gather_down..infiltrate2[10]` bytes the booking named are ours' own step from 15602 to
15603: every gather building's `recharging` advances by one on both sides. The record that changed in ours on
15603 and has no revert fit is the capital `0/2000`'s `gather[k]`, the rally of round 26's `paused` package on
15,602: (41016, 43416), action 0, on a forest tile.

**The value diff.** Theirs' sum fits a lattice of `(x, y)` for that record (`x` + 1 moves `y` by 1,019), and
one lattice point is a building point within the City arm's reach: **(42432, 44352)**, the position of who=0's
Woodcutter `0/2011` (type `0x1a2`) on the same state. So theirs snapped the rally to the camp, and ours kept the
point that was pressed:

| state | record | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 15603 | `0/2000` | `gather[k]` (x, y, action) | (41016, 43416, 0) | (42432, 44352, 0) | (42432, 44352, 0) |

**The rule** (`docs/PRODUCTION.md`, "The snap's search"). `Group::action_gather_point@006ff1b0` asks
`ObjectsData::find_building@0065d260` with radius 0x600. The radius only picks the ring,
`(0x600 + 0x2ff) / 0x300` = 2, and the call walks the cell chains of `circle_radius[2]` cells round the point.
It measures `vector_dist` of the **tile** offsets (`65d46b`..`65d4b5`), so the camp is (8, 5) tiles away and
two cells and one off. Ours measured world units against 0x600, and the camp is 1,725 away by that measure. Two
predicates of the same call were also wrong in ours. `SEARCH_FRIENDLY` is `valid_search`'s case 1, the owner
alone, where ours took allies. The camp must also be finished (`WallData::is_active`, vslot `+0x4c`). Built in
`Sim::nearest_friendly_building` (`crates/sim/src/cities/rally.rs`).

**Row 1 is whole**: 24,001 of 24,001 states on all twelve lines (`SCORES_ELEVENTH[0].moved`). The other seven
rows print as pinned. The eleventh reads **4 of 8 whole** (`HELD_OUT_ELEVENTH_LINE` (3, 8) → (4, 8)) and joins
`SPENT` at this leaf (DECISIONS 170 §3, §4). Tests:
`row_1_s_capital_rally_snaps_to_its_woodcutter_across_the_ring` (rondata; the world-unit distance turns it red
with the value diff above), and `a_city_s_rally_snaps_across_the_ring_s_cells_to_its_own_finished_camp` (sim).
A mutation of each of the three predicates (the distance, allies taken, an unfinished camp taken) turns the sim
test red.

**What is not established.** The list arm (a ring past 9) is not built and no caller asks for it. The tie rule
(`<=`, so the later camp in the circle's order wins) is read from the listing, and no diff has a tie in it.
`Search::valid_filter`'s `FILTER_TYPE` arm is taken as the type's `is`, which no unit answers for a building
ident.

## 20.2 Row 61 on 3938: the Gun Mahout bears from its howdah (items 5015, 5020)

**Whole: twelve of twelve lines, 5,177 of 5,177 states** (item 5020). The original ends this game itself on 5176.

**The unit is who=2's `2/63`, not `1/63`** (run1984, `print_ranges … 3936 3941`). It is a **Gun Mahout**: `TY` 213,
`TI` 263, land, piece 213, army 1, three guys. It walks west at 28 a frame under a move, with an attack on `0/10`
(uid 17) and a group's `ATTACK_TO` behind it. On 3938 its guy 0 goes to animation 10, `CHAR_ATTACKWALK`, and its
turret bears for the first time on both sides. Item 5015 named `1/63`, an idle Crossbowman, by reading the joint
solve's `placed` key `(63, 1)` as who=1's; the ranges put the parted run in who=2's record 63. **A solve's
record number names no owner**: name the unit off a ranges print before reading its chain.

**The value diff** (units range 6957 and on, record 63, guy 0, `turret_angles[0]` = `des_turret_angles[0]`):

| state | ours before | theirs (run1984) | ours now |
|---|---|---|---|
| 3938 | 142278656 | 150011904 | 150011904 |
| 3939 | 143851520 | 151650304 | 151650304 |
| 3940 | 145293312 | 153223168 | 153223168 |
| 3941 | 146866176 | 154992640 | 154992640 |

**The direction: both sides aimed, and ours aimed from the wrong point.** `Guy::set_all_pivots@005d8bc0` measures
each node's bearing from the unit's point plus the node's own vector (`docs/COMBAT.md` §54). `pivot::NODES` had no
row for piece 213, so ours bore from the unit's square (the module's SEAM). The gap is about 0.65°, which is the
sideways step of a vector a few tens of units long at the target's 1,872. That is the size of a howdah's offset.

**The row** (no capture): `get_position.py … entries 213` on run1385p's packet, the lobby item 3713 read the
musket's bays from. Node 4 at `(anim 0, time 0)` is `(5.76, −0.94, 62.36)` (`0x40b851eb`, `0xbf70a3d8`), with
`RData +0x88` 1.0. run1579's frame-0 packet holds no stored row for the piece. Built as `NODES`' `(213, 4)`.
`print_ranges … 3930 4188` then reads 0 ranges, and the eleventh's score test reads row 61 whole.

**Item 5015's sums, read again**: the one-byte fit on `turret_angles[2]` and the drifting Δa on 3939, 3940 and
3945 were `turret_angles[0]` and its `des` drifting by a few hundred thousand a frame, four bytes each, two fields.

**What is not established.** The integer form's float lands for piece 213's node are not swept (the module's
"its own sweep"); 3938..=4188 and the game's end agree, and the killer reads four frames.

## 20.3 Row 101 from 15729: the Forbidden City's city (item 5016)

**The parting, read off ours by name.** The solve on state 15729 (`adler_solve.py`, which now names a repeated
field by its ordinal, `encrypt#k`) printed leaders 0, 1 and 2 changed against the state before; the leftovers move
every frame, and the solve on 15728, which agrees, prints the same shape. What is new on 15729 is leader 0 alone:
`flags[3]` 2 → 0 (`0x2000000`, the ledger's dirty bit), `gather_stamp` (`who..ally_mask[1956]`, +0x7ac) 15568 →
15728, and food and timber `resources` and `income` (`encrypt#4`, `#6`, `#13`, `#15`) 1120 → 1280. Both sides hold
the dirty bit on 15728, which agrees, and `(0 + 15728) % 8 == 0`: both recompute, and the rates differ.

**What changed the rate.** A probe on `economy::process` (reverted whole) diffed ours' holdings between the dirty
recomputes of 15568 and 15728: one city more, a centre and no site (`buildings` 1), and `wonders` 16 → 48 (bit 5,
`0x213`). `RON_DEBUG_BUILDS` named it: who 0's Forbidden City `0/2018`, `jc` 499,823 of 500,000 on 15720, finished on
15721 with city 5 of its own. **The direction: ours computed a city's ten** (`CITY_GATHER`, + 160 sixteenths on food
and timber); `LeaderData::calc_city_resources@006d5530` pays a city whose centre `is(0x213, 0)`
`FORBIDDEN_CITY_BASE_GATHER` (`50 resources`) in each non-zero `CITY_GATHER` slot (`:205`–`220`), and lays
`FORBIDDEN_CITY_GATHER` (`25% bonus`) on the trade and the building walk before the CEO's (`:159`–`165`). Ours built
neither (`docs/ECONOMY.md`, "`CITY_GATHER[t] * 16`").

| record | field | ours before | ours now, and theirs' sum |
|---|---|---|---|
| leaders 0 (who 0), state 15729 | `resources[0]`, `income[0]`, `resources[1]`, `income[1]` | 1280 each | 1920 each; the line's sum 113,178,789 on both sides |

**Built** (`economy::city_rates`, `City::forbidden`, `Tuning::forbidden_city_gather` and
`forbidden_city_base_gather`): `a_forbidden_city_s_city_takes_a_quarter_and_fifty_for_ten`. **Row 101 moves**:
leaders 15,729 → 18,685 agree, and its first parting is 18685, builds, leaders and world together; still nine lines
whole, and the eleventh 3 of 8. The percentage arm is one reading: the city it reached has no gatherer and no trade.

### 20.3.1 From 18685: the Red Fort's free techs, before its sight (item 5021)

**Which line leads.** The solve on 18685 (`adler_solve.py`, builds, then leaders): the builds line's one one-byte
fit is range 804, record 2019, `myhits..launch_frames[28]` 20 → 22 — `ObjectData +0x3c`, `mylos` — on the frame the
record goes `flags` 3 → 7, `job_counter` to 0: who 0's building `0/2019` finishes. `RON_ADLER_SOLVE_RECORD=2019`
prints its `orig_type` `[22, 2]`, TypeIndex `0x216`, **the Red Fort** (`LOS 16`, `SCIENCE_LOS 0`, `X_SIZE 8`, `FROM
Fort`): ours' 20 is 16 + 8/2 with no fort term, theirs' 22 the fort term at level 2 (`FORT_UPGRADE_LOS` `[0, 2, …]`;
`Wall::update_los@0063eeb0` reads `fort_upgrade_range[get_fort_los + 4]`, which `types.txt` puts at
`fort_upgrade_los[level − 1]`; the colosseum and furs terms ship 0). The leaders line moves on the same state (leader
0's flags byte 3 to `0x0e`, a run of counts up, `last_building_finished` → 2019) with no fit that names a field, and
the world line follows: the building leads, the leader is its cause.

**The direction: theirs acted.** `Build::activate@00623e20`'s wonder arm (lines 1803–1951) walks, for a finished
Colosseum (`COLOSSEUM_FORT_UPGRADES` 0), Red Fort (`RED_FORT_FORTIFICATION` 1 over `FORTIFICATION`, `0x251..0x254`;
`RED_FORT_TACTICS` 1 over `END_FINALTYPES`, `0x247..0x24a`) or Tikal (`TIKAL_TEMPLE_UPGRADES` 0), every candidate
with `has_preq`, not `has_tech` and `type_eligible(c, 1)`, and calls `Leader::gain_tech(c, 0, 0, c, 1)`; vslots
`+0x15c` and `+0x160` (hits, sight) come after, at lines 2024–2025. Ours carried those ranges only as `gain_tech`'s
wonder-gated free rules, which fire on a later gain, and refreshed hits and sight ahead of the wonder steps. So
theirs' who 0 owns Fortification on 18685, `get_fort_los` answers 2, and the Red Fort sees two tiles further.

| record | field | ours before | ours now | theirs |
|---|---|---|---|---|
| builds `0/2019` (Red Fort), state 18685 | `mylos` (`+0x3c`) | 20 | 22 | 22 (the one-byte fit; the line's sum 3616564305 on both sides now) |

**Built** (`Sim::wonder_activation_grants`, `crate::cities::activate`; `Sim::activate`'s hits and sight moved after
it): `a_finished_red_fort_takes_its_free_techs_before_its_sight`. **Row 101 is whole**: builds, leaders and world
18,685 → 24,001, all twelve lines 24,001 of 24,001; the eleventh (4, 8) → (5, 8). The mutation (the arm answered
false) turns `the_eleventh_held_out_games_score_as_pinned` red on row 101 alone, at exactly the as-found 18685
triple. The Colosseum and Tikal arms are one reading (shipped off); the Hanging Gardens' arm (lines 1436–1660) and
the Statue of Liberty's (lines 1863–1882, shipped on) take other shapes and are not built; the Red Fort's arm's
second gate, `LeaderData +0x6d75 & 1` (in `conquest_wonders`, Conquer the World), is not carried.

## 20.4 Row 41: an unpacking Merchant stands on its heading (item 5017)

**The parting** (run1988, units and guys ranges to 4,559; `print_ranges … 4307 4310`): 4308 whole; on 4309 five
ranges, every one who=1's Merchant `1/88` (`TY` 11, `TI` 61, packed, slot 354), alone on the block:

| record | field | ours before | theirs (run1988) | ours now |
|---|---|---|---|---|
| units 88 (`1/88`) | `angle` (the heading; `dest_angle` too from 4310) | 1002159104 | 942342144 | 942342144 |
| guy 0 | `angle`, `last_angle`, `des_angle` | 1002159104 | 942342144 | 942342144 |
| crew guy | `x`, `y`, `z` (and `des_`, `last_`) | 22673, 7059, 230 | 22666, 7043, 227 | 22666, 7043, 227 |

The solve's units (9, 1) to (13, 1), (26, 0), (33, 0) and (34, 0) were the walk's own changes on 4309, not the
parting. **The direction: both sides unpacked on 4309, and ours did it half turned.** `think_merchant` gives the
unpack (`0x290`) on 4307 behind a move to (22488, 7128), where the Merchant already stands. Guy 0 turns toward the
heading 942342144 at 381,774,848 a frame: 1765708800 on 4306, 1383933952 on 4307, 1002159104 on 4308. On the tick
to 4309 the move is gone and `Unit::do_cast@005ebfe0`'s first frame re-seats the rare collector. Ours called
`set_new_location(cell centre, 1)` and then `set_angle(guy 0's angle)`, so the heading took the half-turned
1002159104. The crew figure is 197 units from the unit on both sides, ours at offset (185, −69) and theirs at
(178, −85): the same track, laid on two angles.

**The rule** (`do_cast@005ebfe0`, decompile `:226` and the listing): the re-seat is `set_new_location(x, y, 1, 1)`,
and `5ecbbb`/`5ecbbd` push 1 and 1. `param_4` opens the guy half with `Guy::set_angle(guy 0, heading, 1)`
(`005f8d20:156`), which writes guy 0's angle outright, so guy 0 and its crew stand on the heading before
`set_angle(guy 0's angle)` reads it. `docs/ORDERS.md`'s untargeted arm, step 2, read the third argument and not the
fourth. Built: `SimDoCast::seat_on_cell` takes `Sim::set_new_location_turning`, the arm `do_gather`'s oil-well stand
already uses (item 4415).

**Moved** (`SCORES_ELEVENTH[2].moved`): row 41's units 4,309 → 6,910 states, guys 4,309 → 6,911. **The first
parting goes 4309 (units and guys) → 6910 (units)**, then guys 6911, world 6915; the row stays 2 lines whole.
No other battery's row moved. `print_ranges … 4300 4559` on the build reads 0 ranges. Killer:
`row_41_s_merchant_unpacks_on_its_heading` (rondata). With the plain seat back it reads (1002159104, 1002159104,
[(22673, 7059)]), ours' old values.

**What is not established.** Only a rare collector that is still turning when its unpack starts tells the two seats
apart. A fishing boat (`is(FISHERMEN)`) takes the same arm, and no capture shows one doing that. ~~Row 41's next word,
units on 6910, is not read here.~~ Read by item 5023, below.

**The next word, 6910: a raiding Bark takes the other Merchant Fleet** (item 5023, first act; run1989, units and
guys ranges to 7,160). 6908 and 6909 are whole. On 6910 there are three ranges:

| record | field | ours | theirs (run1989) |
|---|---|---|---|
| units 36 (who=1's Bark `1/36`, `TY` 273, `TI` 323, sea, `Raid`, army 2) | `order.target` `ox`, `uid` | 92, 281 | 162, 285 |
| units 92 (who=2's Merchant Fleet `2/92`, `TI` 318, 57/182 hp) | `targeted` | 1 | 0 |
| units 162 (who=2's Merchant Fleet `2/162`, `TI` 318, 96/182 hp) | `targeted` | 0 | 1 |

**The direction: both sides searched, and each took a different winner.** Only `Object::find_nearby_target`'s exit
writes `targeted`, and each side bumped its own winner, so the search ran on both. It is the Bark's second search on
the tick, after its fire-on-the-move search scored only `2/171` (type not named here). Ours' terms (a probe, reverted), from
(28786, 18976):

| candidate | `attack_dist` + `(targeted+8)·0x30` | `cost·4·attack·100/hits_left` | ×`dmg` 20, +900,000 transport, ×40 Bark | value | score |
|---|---|---|---|---|---|
| `2/162` at (27366, 18336) | 1036 + 384 = 1420 | 200·10·100/96 = 2083 | 37,673,200 | 155,333 | 19,416 |
| `2/92` at (27336, 19512) | 1065 + 384 = 1449 | 200·10·100/57 = 3508 | 38,806,400 | 157,613 | 19,701 |

Both are in the same distance bucket (`dist/0xc0` 7), so the hit-point term decides, and ours takes the more damaged
ship by 1.5 %. Theirs' 92 scored at most 19,416. That means 92's bucket went to 8 or more (an `attack_dist` of 1,152
or more), or its value fell to 162's, or a gate refused it: `check_target`'s region head (a different
`get_tregion` with 92 out of the Bark's range at 1,065), `poor_target`, or `valid_target`. Ours answers none of
these on either ship: `poor_target` is 0 on both (Bark speed 56, the fleets 22). No dump prints theirs' terms.

~~**What is not established.** Which term parts.~~ Read by item 5024, below. Units part next on 6911 and 6912 on
the same three records (the chase that follows the two choices), guys on 6911 (`2/162`'s `guy_flags` 16 / 48).

**The rule: the hit-point term is gated on the type record's attack** (item 5024; run1992, a packet at logger frame
6909). `step4.py --entry 610bc0 --this 16a9a374` (the Bark's `Unit::process`, 48,826 instructions to its return)
reaches `find_nearby_target` twice, as ours does. The first search is the fire on the move. The second (flags
`0x20010`, `max_dist` `0x1200`) scores, at `64955d`..`64974e`:

| candidate | `check_target`'s dist | + `(targeted+8)·0x30` | `compare_target` | score |
|---|---|---|---|---|
| `2/171` | 768 | 1,248 | 37,814 | 5,402 |
| `2/162` | 1,036 | 1,420 | **152,320** | 19,040 |
| `2/92` | 1,065 | 1,449 | **152,320** | 19,040 |

The distances are ours'. The values are not, and they are equal: theirs never enters the hit-point block for either
fleet. Inside `compare_target` (hooks `64e9e4`, `64ea06`, `64ec15`, `64f11b`): `v` is 200 (`cost·4`) on both,
`64ea06` is never reached, `get_damage` answers 20, and the value before the full division is 36,160,000 =
`(200·20 + 900,000)·40`. The gate at `64e9f9` is `cmpl $0, 0x1e8(type)`, the target type record's own attack. It is 0
for the Merchant Fleet. The object's attack, `ObjectData::attack@006469f0`, adds the Dutch term (who=2 is tribe 22),
and that 10 is what ours read. Inside the block the factor is `call *0x120` at `64ea9b`, the object's attack. So
the gate reads the type and the factor reads the object. Two equal scores keep the first scanned (`local_70 <
iVar8`), and that is 162.

Built: `Sim::compare_target` gates the term on `profile(target).attack` and keeps `attack_of` as the factor.
Killer: `row_41_s_bark_weighs_no_merchant_fleet_s_hit_points` (rondata): `targeted` (1, 0) on 162 and 92 on 6910.
With the old gate it reads (0, 1).

**Moved** (`SCORES_ELEVENTH[2].moved`): row 41's units 6,910 → 24,001 states. Builds, ammo, deaths, guys, leaders,
cities, goods and world are whole too, so the row goes from 2 lines whole to 11 of 12. Groups go 6,931 → 23,988:
**the first parting goes 6910 (units) → 10293 (groups)**, and that is the next word. No other row of the eleventh
moved.

**What is not established.** `find_nearby_target`'s guard arm makes the same test (`:346`, `piVar3[6] + 0x1e8`),
and ours' `guard_reach` reads `attack_of` there. Only a guard searching a Dutch merchant or an armed caravan tells
the two apart, and no capture shows that (parked 5024a).

**The next word, 10293: a push's kill leaves the army's dead listed** (item 5026; run2004, groups' and units' ranges
to 10,543). The solve on 10293 fits nothing, and its "changed" list is ours' own step: record 128 grows, `num` 1 → 3,
and record 129 shrinks, 94 → 90. `print_ranges … 10291 10294` reads units whole and record 128 agreeing. One record
parts, 129 (who=2's army 0, slot 1):

| state | record | field | ours before | theirs (run2004) | ours now |
|---|---|---|---|---|---|
| 10293 | 129 | `num` | 90 | 91 | 91 |
| 10293 | 129 | `list[16]`, and every later index one along | `2/261` | `2/260` (dead) | `2/260` |

**The direction: both sides pushed, and ours pruned once more.** On 10292 who=2's Phalanx squad `2/32`, `2/93`, `2/98`
(`TY` 83, `TI` 133, land, all three in army 0's group) is struck from the sea, and `target_opportunity` force-pushes
the squad onto slot 0 (`last_group` 138 → 128). Record 128 is the original's. `2/260`, dead and gone from the objects
before 10291 on both sides, was still listed in record 129 on 10292 on both sides. `Groups::push_group@0070f9e0`'s
second walk calls the named group's vslot `+0x10`, `Group::kill@00714110`, for each member. `kill` finds the squad's
index, shifts the six arrays, writes `stamp` and runs the speed tail. It prunes nothing else. Ours followed the kill
with `army_normalize` (`Sim::army_recount_after_kill`, this crate's recount since item 350), whose `Group::normalize`
half also dropped the dead `2/260`.

**The rule.** The recount after a push's kill leaves the list as `kill` left it. The dead, and a member whose `+0x80`
names another slot, stay listed until the record's own normalize. The counts are taken over the live members the
group names, as before. Built: `Sim::army_normalize_as(who, slot, prune)`, with `army_recount_after_kill` passing
`false`. The killer is `row_41_s_army_group_keeps_its_dead_through_a_push_s_kill` (rondata): record 129 on 10293 lists
91 with the dead `2/260`.

**Moved** (`SCORES_ELEVENTH[2].moved`): row 41's groups 23,988 → 24,001 states. **The row is whole, 12 of 12 lines
to 24,000**, and the eleventh reads **7 of 8 whole** with item 5020's row 61 (`HELD_OUT_ELEVENTH_LINE` (6, 8) → (7, 8)
on the merged tree). No other row of the
eleventh moved. `print_ranges … 10287 10543` on the build reads 0 ranges.

**What is not established.** The stale-pointer half of the prune went with the dead half, on the same reading of
`kill`; no capture has parted on it. The army's counts after the kill are still this crate's, taken over the live
members the group names (`docs/GROUPS.md` §3.4). The sea attacker that struck `2/32` is not named here: record 128
agrees, so both sides pushed the same squad.

## 20.5 Row 81: the city alarm's building group takes a closing army's slot (items 5018, 5022)

**The parting is a window, not a drift.** Run1978's groups line parts on state 3826 and agrees again from
3867 to 5572: 41 states. Every other line agrees through them. So both sides do the same reorganisation on
3825, and they differ only in a record that the next push overwrites.

**Ours on 3825** (its backtrace; the journal has the steps): a hit on who 2's city building runs
`city_struck_alarm`, which pushes `[2/2033]` into slot 131, army 2/0's (`get_num` 0 there). Then
`armies_emergency(2)` closes army 2/0, and ours' emitter prints the closed army's record on 131.

**The value diff, from theirs' sum.** Ours' 3826 line with slot 131's ranges replaced by the building group's
image fits theirs' Adler exactly (`groups` 3828750593), with `stamp` 3825. Seven other candidates don't fit
(`stamp` 3824, 3826, 3866, and each with `order_num` 0). The image is the one ours itself prints on 3867 for
the next push into the slot, with the stamp changed:

| state | record | field | ours | theirs (the fit) |
|---|---|---|---|---|
| 3826 | 131 | `num`, `army`, `stamp`, `buildings` | 0, −1, 1658, 0 | 1, −1, 3825, 1 |
| 3826 | 131 | `ox`, `oy`, `o_dist`, `o_angle` | 2665, 38207, 0, `0x84c20000` | 0, 0, 0, 0 |
| 3826 | 131 | `order_num`, `think_frame`, `form_num`, `who` | 2, 3807, 19, 2 | 2, 3807, 19, 2 |
| 3826 | 131 | `list` | none | `[2033]`, offsets and `angles` 0 |

So in the original slot 131 is one record. `push_group`'s `copy_group` overwrites the army's group there,
keeping `order_num`, `think_frame` and `form_num`. `Army::close` then writes `army` −1 on the record its
`list[0]` names, which is now the building group. Ours keeps the army's `GroupState` apart and seats it as an
orphan on the same slot (`close_army` → `seat_orphan`), and the emitter (`group_slot_image`) prefers it.

**The build (item 5022): the recount, not the close, seats the record.** Ours' orphan on 131 came from
`army_normalize`'s `remove_group` arm, which `armies_emergency`'s `army_process` reaches before `close_army`:
the army's members no longer name slot 3, so its list prunes empty and the arm seated the army's emptied
record over the push's entry. In the original `Army::normalize@006f9b50` asks the slot's one record, which is
the push's; it removes it because its `buildings` byte (`+0x49`) is set (the arm is `num == 0 || buildings`),
and `Army::remove_group@006f8b50` writes `army` −1 on it, the army's number still being there since
`copy_group` leaves `+0x8`. So the arm now leaves the slot to a pushed building group that names it, stamped no
earlier than the army's record (`crates/sim/src/ai/army.rs`, `army_normalize`). The stamp keeps out a stale
entry from before the army took the slot (row 88's 741), which the army's record still replaces. The killer is
`a_building_push_onto_an_army_s_emptied_slot_keeps_the_slot_when_the_recount_drops_it`. With the arm removed by
`tools/mutate.py`, it alone of `ai::army::tests::` fails.

| state | record | field | ours before | ours now = theirs |
|---|---|---|---|---|
| 3826 | 131 | groups Adler | 1911495189 | 3828750593 |
| 3826 | 131 | `num`, `stamp`, `buildings`, `list` | 0, 1658, 0, none | 1, 3825, 1, `[2033]` |

Groups now agree to 5572, as 5018's window said, and part next on 5573 (ours 701661053, theirs 3475472245).

**What is not established.** A units push onto a slot whose army still names it, with live members: the
original's normalize then keeps the pushed record as the army's group, and ours seats the army's record as an
orphan (no row has shown it). `Army::close` on a slot a push took, with no recount between: it halts the
pushed record, and ours halts the army's list (not reached here; the recount drops the group first). Why
`get_num` reads 0 on army 2/0's slot while 48 and 50 stand (ours: their `+0x80` no longer names it). Groups
part again on 5573 and from 5584. ~~The units, world and other lines part from 5524, and ours holds `game_over`
from 22648. None of these is read here.~~ (Item 5025, below: a capture's close, and every line now agrees to 6007.)

**The world on 5524: a Lakota captor's farms close with reason 0 (item 5025).** Run2002's ranges (`docs/RUNS.md`)
name the parting. On 5523 who 1, the Lakota, take who 2's Village `2/2024`, which becomes `1/2052`. Its Farms
`2/2044` (centre cell (17,32)) and `2/2045` ((16,32)) close on both sides. Ours closed them as a transfer:

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 5524 | world cell 1936, 1937 | `flags` | `0x4000` (`BUILDING`) | `0x2` (`CLOSED`) |
| 5524 | world range 3624 | each farm's footprint, `mask & 3` | 3 | 0 |

`Cities::capture_city@00733380`'s close loop over `local_74` (`00734e93`) skips a city centre and disbands an
inactive member. Otherwise it calls `close` (vslot `0x150`) with `(reason, -1, 0)`, and the reason is **0** when
the member is a Farm (`is(0x1a1)`) or Granary (`is(0x1a7)`) and the captor holds the Lakota bonus
(`has_tribe_bonus(0x13)`). Every other active member gets **5**. These are the members that the head's walk does
not swap, so nothing takes their footprint. Reason 0 unmasks the footprint and marks the centre's cell. Ours
passed 5 to every member. The build is `Sim::capture_close_reason` (`crates/sim/src/cities/capture_view.rs`), and the
killer is `cities_tests::a_lakota_capture_closes_the_city_s_farm_and_unmasks_it`. With the arm mutated off by
`tools/mutate.py`, it alone of `cities_tests::` fails. On the build, `print_ranges … 5523 5774` reads 0 ranges on
units, guys and world. The 5529 units and guys parting (who 2's slot 254, a guy's `end_time`) went with it.

The row moves on every line (`SCORES_ELEVENTH[4].moved`). Units, groups and guys first part on 6007, ammo on
6008, world on 6011 and leaders on 6012. Ours' `game_over` moves from 22648 to 12058. **What is not established**:
~~the 6007 parting~~ (item 5027, below: a build group's non-builder walks to the site) and the 12058 end; a Granary under a Lakota capture (the export's arm, which no capture has shown);
`refresh_nearby_tiles`, which reason 0 skips (the ranges agree to 5774, so nothing it would write differs there).

**From 6007: a build group's non-builder walks to the site (item 5027).** Run2003's ranges (`docs/RUNS.md`) name
the parting: 6005 and 6006 agree whole, and on 6007 one unit parts, the person's Caravan `0/12` (`TY` 9, `TI` 59,
land; `RON_DEBUG_UNIT`). On 6006 the recording groups it alone and sends a `build` of type 437 at (44448, 40416):
§20's build round names "§9's builder", and on this start object 12 is a Caravan. Both sides place the site
(builds agree to 6044 as before). Both push the person's `[12]` onto groups record 1. **Theirs acted**: the Caravan
takes a walk and turns; ours left it on its `Trade`:

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 6007 | units 12 (`0/12`) | `orders_x`, `orders_y` | 42360, 41736 | 44376, 40344 |
| 6007 | units 12 | `form_mod`, `tolerance`, `unit_masks` | −1, 0, 0 | 50, 384, 10 |
| 6007 | units 12 | `angle`, `dest_angle` | 1431655765, 1431655765 | −295960576, 650575872 |
| 6007 | units 12 | `path.length`, the order list | 0, one `Trade` | 4, a walk |
| 6007 | guys of 12 | `cur_anim`, `stopped` | 2, 1 | 7, 0 |
| 6007 | groups 1 (`[12]`) | `facing` | 0 | 1 |

`Group::action_build@00707510` places the site and calls `action_swarm_around(site, who, queue, BUILD_AT, 1)`.
`Group::action_swarm_around@0070fbe0`'s member walk adds a `BUILD_AT` or `REPAIR` member whose `TypeIndex` is
neither `0x32` nor `0x33`, that carries no peasants and has no Civilian spell to cast, to a scratch group on the
stack (`local_a58`, `Group::add` at `00710207`). Its tail calls `action_move_to(&local_a58, site x, site y,
QUEUE_NEW, 0, 0, MOVE_TO, 0, -1, -1, 0)` when the scratch group holds anyone. Ours modelled the scratch group as
empty (a `SEAM`). `facing` is downstream: the Caravan turns past 90° under the walk, and `Unit::set_angle`'s
group arm toggles its group's (record 1's) byte. The build is `SimSwarm`'s scratch group
(`crates/sim/src/groups/swarm_around_view.rs`). The killer is `cities_tests::a_build_group_s_non_builder_walks_to_the_site`.
With `scratch_num` mutated to 0 by `tools/mutate.py`, it alone of `cities_tests::` fails. On the build,
`print_ranges … 6005 6257` reads 0 ranges on units, groups and guys.

The row moves on every line but walls, whole already (`SCORES_ELEVENTH[4].moved`): units 6,007 → 13,045 (first
11116), groups 6,007 → 13,230, guys 6,007 → 13,051 (first 11116), world 6,011 → 13,104 (first 7683), leaders
6,020 → 9,827, items 7,761 → 23,937. The row's first parting is world on 7683 (ours 1410408702, theirs
1778655502). Ours' `game_over` on 12058 (parked 5025a) is gone: ours plays to 24,000, as theirs does.

**What is not established.** The member test reads ours' `worker_of` (a Citizen answers `0x32`, every other unit
`0x7fff`), so a `0x33` builder that is no Citizen here would walk instead of build; no row has shown one.
`Group::get_num` on the scratch group is read as its length. The `REPAIR` arm takes the same walk, and no capture
has shown it.

**From 7683: a garrisoning wagon's figure catches up after its disc is cleared (item 5028).** Run2020's ranges
(`docs/RUNS.md`) name one byte: 7680 to 7682 agree whole, and from 7683 world record 1659 (cell (39, 27)),
`block.body` byte 26, is 0x00 in ours and 0x10 in theirs. That is unit cell (637, 436) (§26's `(x & 15)·16 + (y &
15)`, bit 212). It holds to 7711, and nothing else parts to 7933. The solve's other four one-byte fits were not it.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 7683 | world 1659, unit cell (637, 436) | `block.body` byte 26 | 0x00 | 0x10 |

**Theirs acted.** On 7683 who 1's Supply Wagon `1/158` (`TY` 13, `TI` 63, land; `RON_DEBUG_UNIT`), under `[Move,
Garrison { building 74 }]`, goes inside in its own work: `on_map` false, its orders empty. On 7682 its unit stands
at (30694, 20832), unit cell (639, 434), and guy 0 at (30696, 20831), (639, 433), a cell behind. Its `coll_size` is
2. `Unit::go_inside@0061a2e0`'s `insert_inside` clears the disc round (639, 433) through `remove_from_world`.
`Unit::process@00610bc0` then runs the figures with no test between, and guy 0's `Guy::move@005d9240` ends in
`Guy::set_new_location(target, 0)` (`LAB_005d96cb`). `Guy::set_new_location@005d86f0` gates `CollCheck::move_unit(old,
new, coll_size)` on the domain, `guy_num < squad_size` and a unit-cell change, and never asks for the map. The clear
pass takes row 431, already clear. The set pass paints row 436, x 637..641. Of those cells, x 638..641 lie under
who 1's Supply Wagon `1/185`'s disc in both sides, so the one cell left apart is (637, 436). Ours stepped the figure
too, but `coll_follow` moved no bits for a unit off the map (a `SEAM`; `docs/COLLISION.md` §25.1 built only the
scholar's seating).

**The build.** `Sim::coll_follow_off_map` (`crates/sim/src/movement/step.rs`), called from `process_movement_on`
beside `coll_follow` with the figure's point before the step: a unit alive, off the map and with no `coll_at`
moves the disc from that point to the figure's new one. The killer is
`cities_tests::a_figure_catching_up_after_its_unit_went_inside_paints_its_new_row`. With the `coll_move` dropped
by `tools/mutate.py`, it alone of `cities_tests::` fails. On the build, `print_ranges … 7680 7933` reads 0 ranges.
A second capture backs it: the Spanish gunpowder pair's run1304b widening parts 97 keys against 98. Who 1's `1/122`
`half_step` on 4878 (ours 1, theirs 0) now agrees, and it parts again with the rule mutated off.

The row moves on world alone (`SCORES_ELEVENTH[4].moved`): world 13,104 → 13,133, first 7683 → 13133 (ours
3155325249, theirs 2407100797). The row's first parting is now leaders on 9827 (ours 156760085, theirs 933230558).

**What is not established.** A unit going inside on a frame its figure stands on its target paints nothing new, by
the reading; only this arm has a diff. Any other off-map figure step (a passenger carried by its boat, if one is
moved that way) is not read. `coll_follow_off_map` asks `alive`; the original's `Guy::process` does not, and a unit
its own work killed off the map is not read.

### 20.5.1 From 9827: a Sunkawakan's blow on a Farm pays its owner food (item 5045)

**The take.** Run2021 (`docs/RUNS.md`) holds every line's ranges from 9823 to 10077. `print_ranges … 9824 9830`
names one record: leaders record 1 (who 1, the Lakota), `encrypt`'s food words. None of the solve's ten fits was
it; the solve's candidates were all in record 0.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 9826 | leaders 1 | `bucket[0]`, `leftover[0]` | 1473, 6388 | 1473, 6388 |
| 9827 | leaders 1 | `bucket[0]`, `leftover[0]` | 1475, 2528 | 1477, 2471 |
| 9828.. | leaders 1 | `bucket[0]`, `leftover[0]` | theirs −2, +57 | |

Both sides pay the same 10,540 a frame against a divisor of 7,200 (`GATHER_RATE` 450 × 16), before and after. So
on 9826 theirs made a one-off grant of 14,343 sub-units, 2 × 7200 − 57, that ours did not. **The direction**:
theirs acted.

**The reading.** The writers of `LeaderDataEncrypt::leftover` (`+0x18`, XORed with `0x3421`) are
`Leader::do_gather@006ce450` and `Object::do_damage@0064a480:1068`–`:1131`. The second arm is on the path that did
not kill, after the Flamethrower's garrison arm and after the return a target that is not Build-proper (vslot
`0x20`) takes. Its gate is the attacker's `is(SUNKAWAKAN, 0)` (`0xcd`, the lineage). The good is the target type's
`get_good` when `build_flags & 0x40`, or else its `get_enhancing_good` when it is a gather enhancer, and it must be
food, timber or metal. The pay goes to the attacker's own leader, with no owner, alliance or tribe gate:

```text
d = GATHER_RATE × 16
leftover[good] += (LAKOTA_CAV_DMG_BONUS × d × local_28) / 256     (local_28: the whole hits take_damage was handed)
while leftover[good] >= d: leftover[good] −= d; n += 1
bucket[good] += n                                                 (collected is not written)
```

`LAKOTA_CAV_DMG_BONUS` is the file's `1/3`, which loads as 85 under `Fraction(256)`. The arithmetic closes exactly:
`85 × 7200 × 6 / 256` = 14,343, and 86 would give 14,512. **The unit.** A probe (`ace8bb6ae`, reverted whole by
`800961a2c`) printed the arm's one call to 9828: on 9826 who 1's `1/456`, `TypeIndex` 208 (`RIFLEHORSE`, land, in
the Sunkawakan line), strikes who 2's Farm for 6 whole hits, and the pay is 14,343. `docs/NATIONS.md` had listed the
constant as "not carried".

**The build.** `Sim::sunkawakan_pay` (`crates/sim/src/combat/fight/sunkawakan.rs`), called from `do_damage_round`
after `flame_garrison` on a Build-proper target that survived; `Tuning::lakota_cav_dmg_bonus` (85) and its
`LAKOTA_CAV_DMG_BONUS` slot; `ids::ty::SUNKAWAKAN`. The killer is
`cities_tests::a_sunkawakan_blow_on_a_farm_pays_its_owner_the_food`. With the call dropped by `tools/mutate.py`, it
alone of `cities_tests::` fails (exit 101). On the build, `print_ranges … 9824 10077` reads **0 ranges** on every
line.

The row moves on leaders alone (`SCORES_ELEVENTH[4].moved`): leaders 9,827 → 13,136, first 9827 → 13133 (ours
131726537, theirs 1432943687). The row's first parting is now units and guys on 11116 (units ours 1886664613,
theirs 2111280).

**What is not established.** The timber and metal arms, and the enhancer arm (a Granary, Lumber Mill or Smelter
struck): the reading, with no diff. A blow from a projectile: `this` is the shooter whichever way the blow arrives,
by the reading, and the Sunkawakan line is melee here. A wrapped product (a blow over about 3,500 whole hits) is
carried as the original's 32-bit wrap; none has been seen.

## 20.5.2 From 11116: a bribed Cannon's crew keep their packed pieces (item 5049)

**The take.** Run2023 (`docs/RUNS.md`) holds every line's ranges from 11112 to 11366. `print_ranges … 11113
11118` names one record: units and guys record 26, who=2's `2/26`. It is who 2's Bribe copy of who 1's Cannon
`1/29` (`TY` 218, `TypeIndex` 268, land, `PACKS`; `RON_DEBUG_UNIT`), at the old one's point (22056, 21624),
with the old `damage` 12 and `unit_masks` `0x5108c`. Both sides bribe on the same frame and make the copy.
Neither of the solve's two fits was the parted field.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 11115 | units 29 (`1/29`) | guys 0..3 `gpiece` | 1626, 14298, 26970, 39642 | the same |
| 11116 | units 26 (`2/26`) | guy 0 `gpiece` | 218 | 218 |
| 11116 | units 26 (`2/26`) | guys 1, 2, 3 `gpiece` | 12890, 25562, 38234 | 19226, 31898, 44570 |
| 11117.. | units 26 | guys 1..3 `end_time` | the plain piece's | the packed piece's |

Each crew figure of theirs sits `0x18c0` (`num_unit_pieces_per_gender`) above ours, and guy 0 does not.
**The direction**: both sides act. Ours re-pieced the crew; theirs left them alone.

**The reading.** `GraphicPieces::get_unit_gpiece@0090c030` takes the gender slot (`:153`–`:164`) when `param_5`,
the packed bit, is set, or for a type that does not pack (`+0x2b8 & 4`) and an odd object number. A Cannon packs,
so its gender slot is its packed piece. `Unit::init@00612100:376` sets `unit_masks |= 0x80000` for such a type,
so `init_unit` pieces all four figures of the copy packed (`:530`–`:548`: `Guy::init_real`'s `update_gpiece`, then
`Unit::update_gpiece`). `Unit::swap_team@006118d0` then copies the old unit's `unit_masks`, which clears the bit
(`:62`–`:67`). Its per-guy loop (`:81`–`:105`) runs `0 .. guy_mark`, the old figure's `+0xb5` (1). That loop
copies `stopped`, the point, the angle and the turret words, then calls **`Guy::update_gpiece`** on that figure
alone. So guy 0 is re-pieced plain, and the crew keep `init_unit`'s packed pieces until the next
`Unit::update_gpiece`. Ours' `copy_figure` called `Unit::update_gpiece`, which walks the crew too
(`gpiece_walk`), and it copied `stopped` and the turret into every figure.

**The build.** `Sim::squad_update_gpiece` (`crates/sim/src/spells/bribe.rs`) re-pieces `0 .. SQUAD_SIZE` with
`Guy::update_gpiece`'s packed test. `copy_figure`'s per-guy copy is cut to the same figures. The killer is
`spells::cast::tests::a_bribed_packer_s_crew_keep_their_packed_pieces`. With `copy_figure`'s re-piece put back as
`update_gpiece` by `tools/mutate.py`, it alone of `spells::cast::` fails (exit 101). On the build,
`print_ranges … 11113 11366` reads **0 ranges** on every line.

The row moves on units and guys (`SCORES_ELEVENTH[4].moved`, `tools/repin_held.py --row 81 --write`): units
13,045 → 13,127, first 11116 → 13127 (ours 3868684181, theirs 2688642965); guys 13,051 → 13,133, first 11116 →
13133. The other seven rows score as pinned. The row's first parting is now units, builds and ammo on 13127
(builds ours 1826208816, theirs 418561105; ammo ours 2729596351, theirs 907105557).

**What is not established.** The per-guy copy's cut (`stopped` and the turret words) rests on the reading: on
11116 the crew's `stopped` is 1 and their turret words are 0 on both sides either way. A crew figure's `track`
after the copy is `init_unit`'s packed piece's on both sides (guy 2's `track_dx` 163, `track_dy` −24), so a
packed piece whose track differs from the plain one's has no diff yet. Neither does a bribed squad whose
`guy_mark` is not 1.

## 20.5.3 From 13127: who 2's city takes another target (item 5052, the first act)

**The take.** Run2027 (`docs/RUNS.md`) holds every line's ranges from 13123 to 13377. `print_ranges … 13124
13128` names one event: 13124 to 13126 agree whole. On 13127, who 2's city centre `2/2042` (build type 0, `max_range`
15, `min_range` 0, at (23904, 25440)) fires its new round at another unit. The solve's one-byte builds fit was the
parted field.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 13127 | builds 2042 (`2/2042`) | `attack_ox` | 83 | 116 |
| 13127 | units 83 (`1/83`) | `targeted` | 3 | 2 |
| 13127 | units 116 (`1/116`) | `targeted` | 0 | 1 |
| 13127 | ammo 3 | `ox`, `land_x`, `land_y`, `total_time` | 83, 24123, 26567, 7 | 116, 24262, 23257, 9 |

`1/83` is who 1's Fusiliers (`TY` 86, `TI` 136, land; `RON_DEBUG_UNIT`), standing with no orders at (24120, 26568),
hp 135/200. `1/116` is who 1's Musketeers (`TY` 49, `TI` 99, land) at (24264, 23256), hp 111/142, under an `Attack`
of `2/165`. Units part only on `targeted`, which is `find_nearby_target`'s bump on its winner (`00649ba6`). Its
Δa of 0 is the bump moving from one record to another. **The direction**: both sides search, and they pick
different winners.

**Ours' search on 13126** (a probe, `ce9552784` to `bcc9511d3`, reverted whole by `911bcf9ef`). `2042`'s target is
already 83 (picked on 13110 on both sides, since builds agree to 13126), and ours shoots 2 arrows (`base` 0,
`most_shots` 2, the garrison's attack 70). Every candidate passes `is_in_range`:

| candidate | raw `attack_dist` | dist + `(targeted + 8) × 0x30` | `compare_target` | score |
|---|---|---|---|---|
| `1/83` | 360 | 840 | 101,556 (the current-target /2 in) | **20,311** |
| `1/116` | 1,464 | 1,848 | 121,351 | 12,135 |
| `1/125` | 1,992 | 2,376 | 117,226 | 9,017 |

So theirs' 116 needs 83's score under 12,135, or 83 refused. 116 is ours' second best. **What was ruled out by the
reading** (`find_nearby_target@00648da0`, `check_target@00649e00`, `valid_target@00648ba0`,
`valid_target_const@006472c0`, `is_in_range@006486b0`, `Build::find_target@00622c80`): the halving pair
`local_68/local_6c` (`:392`) is set only for a unit searcher, so it is −1 here. `local_50` is unit-only too.
`check_target`'s tail returns 1 for a unit candidate unless `poor_target` refuses, and ours asks the same. The seen
test (vslot `0x48`) is carried (`target_is_seen`). The min-range arm is dead at `min_range` 0. The search's
`max_dist` is ours' `radius`.

~~**What is not established.** Which of theirs' terms puts 83 under 116.~~ Answered by item 5054, below: the
current-target ÷2, which ours skipped on a re-made unit.

**The packet** (item 5054). `step4.py --entry 622c80 --this 16995954` on run2030's packet runs theirs' search to its
return, with 5024's hooks and more inside `compare_target@0064e5c0`. `1/116` agrees term for term with ours:
dist + term 1,848, value 121,351, score 12,135. `1/83` parts at the current-target arm:

| term (theirs' site) | theirs | ours |
|---|---|---|
| `v × attack × 100 / hits_left` (`64eabd`) | 440 × 200 × 100 / 135 = 65,185 | 65,185 |
| current target, `+0x1b8` arrows 2 → ÷2 (`64eb6e`) | **32,592** | 65,185 (arm skipped) |
| `damage` ≠ 0 → ×3/2; not moving, not supply (`64ebc6`) | 48,888 | 97,777 |
| × `get_damage` 5 (`64ec31`) | 244,440 | 488,885 |
| combat role ×20, +1,000,000, ÷(`full` 0 + 1) (`64f11d`) | 5,888,800 | 10,777,700 |
| ÷100, the cap past 100,000 | **58,888** (score 11,777) | 101,556 (score 20,311) |

So theirs takes 116 at 12,135 over 83 at 11,777.

**Why ours skipped the arm.** The arm (`64eaf1`..`64eb29`) compares the building's `attack_ox` (`+0x7c`) and
`attack_who` (`+0x81`) with the candidate's `o` and `who`: an object number, not an object. The city picked `1/83`
on 13110 and recharged to 13127. In between, ours' `1/83` left the map on 13116 and was made again under its number
on 13119, at (24120, 26568) with the same type and hp 135 (`RON_DEBUG_UNIT`). `add_unit` gives the new one a new
slot (1227 → 1228), and the city kept `Obj::Unit(1227)`, the dead slot, so ours' `target == Some(candidate)`
read false. Units and builds agree to 13126, so the re-make is the same on both sides; only the identity the arm
reads differs.

**The build.** `Sim::compare_target`'s arm compares `obj_o_who` of the held target and the candidate. The killer is
`combat::fight::tests::a_building_s_held_target_is_its_object_number_not_its_slot`: a dead slot under the
candidate's number counts as the current target, and the same number of another leader does not. With the slot
compare put back by `tools/mutate.py`, it alone of the seven `combat::fight::tests::a_building*` fails (exit 101).
On the build, `print_ranges … 13123 13377` reads **0 ranges**.

The row moves on every line (`SCORES_ELEVENTH[4].moved`, `tools/repin_held.py --row 81 --write`): units 13,127 →
16,340, builds 13,127 → 16,350, leaders 13,136 → 15,394, world 13,133 → 15,394, items 23,937 → 24,001 (whole). The
other seven rows score as pinned. The row's first parting is now leaders and world on 15394 (leaders ours 73852228,
theirs 1510008132; world ours 2390726008, theirs 42832744). Item 5065 reads that parting in §20.5.4.

**What is not established.** Other readers of a held target. Ours stores a target as a slot in more places than
this arm (`valid_target` on a building's held target, a unit's `combat.target`). A building's are `attack_ox` and
`attack_who` (`Build::find_target@00622c80` writes them), so its other readers likely see a re-made unit as the same
target too; a unit's holder was not read. Only the arm above has a diff (parked 5054a).

### 20.5.4 From 15394: the Red Fort's +4 (item 5065)

**The take.** Run2053 (`docs/RUNS.md`) holds every line's ranges from 15390 to 15644. `print_ranges … 15391 15395`
names one event. On 15394, leaders part on `reg_terr[1]` (`+0x1460`, range byte 5208): who 0 ours 54, theirs 57;
who 1 ours 99, theirs 96. World parts on 25 cells of region 1. Each is ours' `who2` 1 (or `0xfe`) where theirs' is
0, and three cells ((51, 40), (50, 41), (48, 42)) swap: ours `who` 1, `who2` 0; theirs `who` 0, `who2` 1. On 15395
and 15396 the parting grows to 56 cells, and it holds at 56 to 15644. The other lines agree on every state of the
window. Both sides' cells agree on 15393.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 15394 | leaders 0 | `reg_terr[1]` | 54 | 57 |
| 15394 | leaders 1 | `reg_terr[1]` | 99 | 96 |
| 15394 | world cell 2451 (51, 40) | `who`, `who2` | 1, 0 | 0, 1 |
| 15394 | world cell 2447 (47, 40) | `who2` | 1 | 0 |
| 15394 | world cell 2446 (46, 40) | `who2` | −2 | 0 |

**The direction**: theirs acts. Its border pass writes these cells to who 0 on 15394; ours writes them unchanged.
`reg_terr[1]` reads 0 on 15393 on both sides and the region's count on 15394: both run the same pass over region 1
(`compute_reg_territory`'s zeroing at the region's first cell, the census at its end). The three-cell gap in the
count is the three swapped `who` bytes.

**Ours' pass** (a probe, `73f73abbb` to `a9d0ae390`, reverted whole by the next commit). The fix that starts it is on
15384, on both sides: the pass reaches region 1's tail on 15394 at 256 cells a frame. Ours' held target equals a
fresh fix on every frame from 15385 to 15393, so the sources do not move between the fix and the cell. The one source
the 15384 fix adds over the 15208 fix's list is who 0's building at (39936, 41088) (ours' slot 184), orig type 120: `0x216`,
**the Red Fort**. It is a fort source at bonuses 16 (`FORT_UPGRADE_TERR[0]` 2 + `CIVIC_UPGRADE_TERR[7]` 14), limit 72.
At cell (51, 40), d 52, ours' cost is 5 × 52 × 256 / (11 + 4 × 16) = 887. Who 1's city wins there at 732 and who 0's
city is runner-up at 749. Theirs gives who 0 the cell over who 1, so it needs a who 0 claim under 732. Bonuses of 20
give 5 × 52 × 256 / 91 = 731. The fits on cells (47, 40), (39, 50) and (38, 51) need at least 19, 18 and 19.

**Why.** `World::compute_reg_territory@006b0bb0`'s fort arm asks the fort `is(0x216, 0)` and adds 4 (the
`local_38 + 4` beside the call). Ours carries the arm (`territory::fort_source`'s `red_fort`, `Tuning::red_fort_borders`
4), keyed on `Ident::RedFort`. `rondata::load`'s `ident_of` sent every record of the wonder range but the Forbidden
City to `Ident::Wonder` before its `"Red Fort"` arm, so no type ever answered `RedFort`. Theirs' bonus of 20 is the arm
as read; the dump does not print it.

**The build.** `ident_of` lets the Red Fort past the wonder shortcut. Two readers meant the range rather than the
ident, and now read `BuildType::wonder`: `find_friends`' neighbour test (`TypeData::is_wonder_type@00470780`, the
type's vslot `+0x1c`) and `produce_building`'s `BUILD_AT` arm (`BuildData::is_wonder@00472320`, vslot `+0x2c`). Both
are `0x20e..=0x21e`, the Forbidden City and the Red Fort with it. The other `RedFort` readers start answering as their
comments say. `num_wonders` leaves the Red Fort out, `blocked_location`'s wonder cap exempts it (`is(RED_FORT)`), and
the garrison's heal reads its type. The killer is `load::tests::the_red_fort_answers_its_own_ident_and_the_wonder_range`.
With the Red Fort put back under the shortcut by `tools/mutate.py`, it alone of the 30 `load::tests::` fails (exit
101). On the build, `print_ranges … 15390 15644` reads **0 ranges**.

The row moves on two lines (`SCORES_ELEVENTH[4].moved`, `tools/repin_held.py --row 81 --write`): leaders 15,394 →
16,350 (first parting 16348), world 15,394 → 16,342. The other seven rows score as pinned. The row's first parting is
now units on 16340 (ours 963678444, theirs 2159893580), with ammo and guys on 16341 and world on 16342.

**What is not established.** Theirs' bonus of 20 is inferred from the cells and the window, not read off theirs'
state. The Forbidden City's arms of the two range readers were not diffed: this item read no window where
either one meets a Forbidden City (parked 5065a).

### 20.5.5 From 22938: a tied gather spot goes to the lower `o` (item 5069)

**The take.** Run2059 (`docs/RUNS.md`) holds every line's ranges from 22934 to 23188. On 22938 three ranges part, and
they are one event. Who 2's Citizen `2/169` (`TI` 50, born on 22937 at (3528, 31704)) takes its first order, a gather.
Ours sends it to Farm 2050 (uid 270, at (5184, 25152)). Theirs sends it to Farm 2035 (uid 276, at (4224, 24960)). Each
farm's `gather_down` follows the order.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 22938 | units, who 2 `o` 169 | `order.target` `ox`, `uid` | 2050, 270 | 2035, 276 |
| 22938 | builds, who 2 `o` 2035 (Farm) | `gather_down` | 84 | 169 |
| 22938 | builds, who 2 `o` 2050 (Farm) | `gather_down` | 169 | −1 |

**Direction**: both sides act, and they pick different buildings. Farm 2035 already holds `2/84` (`gather_max` 1), but
`2/84` is garrisoned. Its `inside_up` is 34 on both sides, so `is_on_map` (`inside_up >> 15`) is 0 and
`UnitData::is_gathering_at@00608880` answers 0. Both sides therefore count Farm 2035 as having room. Theirs'
`Build::add_gatherer@0062f640` runs `check_gatherers@0062f710`, which prunes `2/84`, and then pushes `2/169` with link
−1. That is theirs' `gather_down` 169 above, and `2/169`'s own link agrees at −1 on both sides.

**Why the choice differs.** `Unit::find_gather_spot@005f5170` scores the two farms equally. Farm 2035 has
`vector_dist(696, 6744)` 6,779, Farm 2050 has `vector_dist(1656, 6552)` 6,761, and both are `/ 192 + 2` = 37. The food
headroom is the same for both. The best score is kept on a strict `<`, so the first farm walked wins the tie. The
original walks `objects[who][i]` from `obj_base[1]` up, which is by `o`. Ours walked building slots. Farm 2035 reuses
the dead Hanging Gardens' `o` and sits in slot 116, after Farm 2050 in slot 113.

**The build.** `GatherSpotSim` walks the owner's building slots sorted by `o` (`orders/jobs.rs`, `find_gather_spot`).
The killer is `cities_tests::a_tied_gather_spot_goes_to_the_lower_o_whatever_its_slot`: two farms tie, with their `o`s
written across the slots both ways. With the sort removed by `tools/mutate.py`, it alone of the 115 `gather` tests
fails (exit 101). On the build, `print_ranges … 22934 23188` reads its first parting on 23014: who 1's units `o` 11
and 62 (`TI` 230), whose `up` parts, and `o` 77 (`TI` 54), whose position parts.

**What is not established.** The other ported searches over the player's buildings (`find_build_spot`,
`find_repair_spot` and their kin) were not read for the same slot-order walk (parked 5069a).

## 21. The launch table whole: every release key of the install (item 5007)

**No game.** The bays' lister (`rondata::artdata`'s `every_release_of_a_bay_piece_s_family_has_its_row`) read 699
keys outside every held family with no row at `6055e4533`: 443 on the bay arm (434 distinct) and 256 on the pivot
arm (242 distinct). Each would have left the figure's square the first time a game fired it (the `fallback` seam).
Every key was measured on the original's own `GraphicPieces::init_position@00901820` and
`get_position@0090b750` under unicorn: run1579's packet first, then the first other packet on disk that holds the
key's animation. The oracle is outside git, under `~/ron-data/lab-experiments/2026-12-03-item-5007/`.

**The bay arm, 434 of 434 at 361 of 361 headings** (`launch::tests::the_original_s_release_agrees_at_every_heading_for_item_5007`):
67 pieces read another's rows (`launch::SAME_AS`), 39 take 99 fitted `BAYS` rows (`fit_bay.py`'s centroids; the
smallest region 5 points), and the Hawk (252) takes two `GUNS` rows, two nodes on one frame. Fifteen keys were
swept off run1579: the walks of 151, 152, 171, 172, 235, 236 and 326, and the Spy's dart (8 and its sets).

**The pivot arm, 201 of 242 at every cell** (`pivot::tests::the_original_s_release_agrees_on_every_cell_for_item_5007`,
201 × 361 facings × 256 turret steps): 24 pieces read another's rows (`pivot::SAME_AS`), 13 take 62 `RELEASES` rows
with 160 float-landing cells, five take `NODES` rows off their `(4, 0, 0)`, and 26 take their own `RData +0x88`.

**What no packet answers.** 41 pivot keys are `CHAR_ATTACKWALK` keys no packet on disk holds, so `init_position`
refuses them everywhere. Eleven of them (329, 681, 1385's eight, 1547) resolve through a `SAME_AS` source whose every
measured key agrees cell for cell: the walk is the source's by the art alone, not swept. The other 30 (148's two,
1576's, 1737's and 4234's eight each, 340, 489, 492, ~~2122~~) have no row, and the lister pins exactly those (parked
5007b). ~~2122~~: 29 since item 5056 read its row off run2031's packet (§25.5). Six measured pieces have no `(4, 0, 0)` on any packet (339, 340, 492, 1576, ~~2122~~, 4234), so their turrets
bear from the hull's square; `every_pivot_release_has_its_first_turret_s_node` names them (parked 5007a). ~~2122~~:
five since item 5043 read its row off run2031's packet (§25.3).

**The held rows, parked 4663a** (`launch::tests::every_held_bay_arm_key_agrees_at_every_heading`): every key the
lister finds held on the bay arm, 2,079, swept the same way. **2,078 agree at 361 of 361.** ~~The one off is the
Carrack's known float landing (292, node 2, `CHAR_ATTACK2` 24, heading 283; item 4625).~~ Pinned in
`launch::BAY_FLOAT_LANDS` by item 5136 (§38.3): 2,079 of 2,079. The sweep found the three
planar `MEASURED` rows of piece 472, chapter two's bowmen (`BOWMEN` Arab, `TypeIndex` 170), two or three degrees off
the original's bearing at every heading. They are `BAYS` rows now (regions of 221, 277 and 124 points), and run112's
own `AMMO` records move with them:

| run112 arrow (piece 472) | guy (x, y), angle | theirs `sx, sy` | ours before | ours now |
|---|---|---|---|---|
| `CHAR_ATTACK2` 9 | (888, 7800), 1,131,216,896 | (975, 7806) | 2 units off (Manhattan) | (975, 7806) |
| `CHAR_ATTACK1` 12 | (1032, 7800), 1,530,593,280 | (1103, 7853) | 2 units off | (1103, 7853) |
| `CHAR_ATTACK1` 12 | (936, 7944), 1,390,804,992 | (1017, 7979) | 1 unit off | (1017, 7979) |

All nine of run112's arrows are exact (`run112_launch_points_are_reproduced_to_within_a_unit`: 6 → 9). Chapter
two's ten golden tests hold. `MEASURED` is empty. One held game's window moved too. On run1425 (the Bantu Modern pair), the Arab Armored
Car `1/82`'s walk round of 4367 (piece 520, now 168's rows) used to leave its own square at (6987, 30793, 230). It
now leaves theirs at (6864, 30683, 384), so the rounds that part go 7 → 2.

**What is not established.** The 30 walk keys (29 since item 5056, §25.5) and the six turret nodes wait on a packet from a game that fields the
unit. The eleven aliased walk keys are not swept.

## 22. `produce_building`'s candidates on the packets (item 5008)

DECISIONS 172 §4. **The instrument.** `Leader::produce_building`'s spiral compares each candidate's score with the
best so far at `006e23e7` (`cmp ebx, [ebp-0x3c]`; the cell is `ecx`, `eax`). Ours makes the same test at `score <
best` in `Sim::produce_building`, where `sim::ai::ai_place::compares` records `(x, y, score)` when a thread arms it.
Nothing in a walk arms it. A call's **list** is every such compare, in order. A call **agrees** when the two lists
are equal entry for entry.

- **Theirs**: `tools/recomp/candidates.py <exe> <packet> <calls.tsv> <theirs.tsv>`. It is `step4.py`'s machine,
  one load a packet, and it undoes every write between calls, so each call runs on the packet as captured. Seat `k`'s
  leader is `0xe3a390 + k·0x6eec`: `leaders` is a static `Leader[9]`, and `0x6eec` is `Leader`'s size in
  `types.txt`. Seat 2 lands on item 4999's `0xe48168`. Every call stops past its list, at an unstubbed import or a
  fault in the site's tail. The tool hooks the common tail `006e25d9` and writes `before-tail` for a call that never
  reached it. Two calls on one load gave 134 compares each, as item 4999's single `step4.py` run did.
- **Ours**: `rondata::diff::checksum_lines::candidates`. It walks the game to the packet's logger frame (a held-out
  row from its recording) and makes each call on a clone of that state. `RON_CANDIDATES_CALLS=1` writes the calls
  from our state: each live city's centre as the anchor, every building type with a tree id, `escrow` 0. The tables
  sit under `~/ron-data/lab-experiments/2026-12-03-item-5008/candidates/<run>/` (`RON_CANDIDATES_DIR`), and a
  machine without them skips and says so.

**Run1967, logger frame 22560** (row 136 of the tenth; `row_136_s_candidates_on_run1967`): **889 of 903 calls
agree**. The 903 calls cover three seats, seven cities and 129 types; theirs took 176 s.

- **7 unfinished**: `t` 418, one call a city. Theirs faults at `0063affe` in `BuildTypeData::calc_gather`, before
  any compare, reading memory the packet does not hold. Those lists are no lists, so the calls count as made and
  never agree.
- **7 parted, all `t` 534, the Red Fort** (a Wonder). Every city's call parts. The lists hold the same cells, and a
  score is twice the other side's in either direction:

| call (who, near) | cell | ours | theirs |
|---|---|---|---|
| 0, 2000 | (51, 49), compare 13 | 1746 | 996 (theirs 35 compares, ours 41) |
| 1, 2000 | (39, 9), compare 7 | 2248 | 1248 |
| 1, 2007 | (20, 13), compare 15 | 17748 | 35248 |
| 1, 2023 | (38, 24), compare 19 | 20221 | 10221 |
| 2, 2000 | (6, 44), compare 10 | 25252 | 12752 |
| 2, 2009 | (14, 50), compare 22 | 2751 | 1501 |
| 2, 2022 | (14, 34), compare 13 | 15253 | 7753 (theirs 32, ours 31) |

  ~~Which arm scores a Red Fort differently is not read. It is a leaf with both sides' values, reported for minting.~~
  Read and built: the city-radius halving's tile (§22.1). The count is **896 of 903** since item 5010.

**Parked 4999a, read** (`parked_4999a_is_the_stable_placed_first`). On the packet, who=2's Tower call from `2/2000`
scores (11, 34) at 16255 on both sides, and the two lists agree whole. The head's Stable (`t` 428, from the same
anchor), placed first on 22560 (§19.7's draws), keeps (11, 34) as its last best, 4255, on both sides. Ours' Tower
call after ours' Stable call scores no (11, 34). Item 4999 put ours' mid-tick list beside theirs' on the tick's input,
so the cell came from the order inside the tick, not from a rule. **What a diff backs**: the counts and the table,
on every gate with the tables on disk.

**What is not established.**

- ~~Every other packet. The calls are taken on held-out rows walked from their recordings, and a word's or a chapter's
  packet needs its walk added to `Walk`.~~ Walked and counted: 67,853 of 67,854 over 107 packets (§22.2).
- The anchors the callers never pass: a city's centre only. Items 4999 and 5006 met `near` as the slot's city's
  building and as an orphan's.
- ~~`t` 418's list in theirs (the `calc_gather` fault).~~ The tool's, not a rule: the thread's TEB was never loaded
  (§22.2).
- Escrow 1: the spiral does not read it, which is not checked.

### 22.1 The Red Fort's site: the city-radius halving reads the cell's centre tile (item 5010)

**The term.** `Leader::produce_building`'s no-city arm (a Fort-lineage type, frame past 0, `starting_resources`
not 8) scores a candidate `d × 1000` and halves it when a tile carries `CITY_RADIUS` (`0x100`). **Theirs reads the
cell's centre tile, whatever the type's size**: `006e1ef9` builds `4y + 2`, `006e1f0f`–`006e1f12` multiplies by
`World +0x18` (the tile width), `006e1f21` adds `4x`, and `006e1f24` reads the word at `[+0x138] + 2·idx + 4`.
The array has no header, so the `+4` bytes are `+2` columns: tile `(4x + 2, 4y + 2)`. `006e1f29` tests `0x100`
and `006e1f35`–`006e1f3c` halves (`cdq; sub; sar`). **Ours read the padded site's tile**, `cand.tile()`.

**Why the Red Fort alone.** The padded site is `cell · 0x300 + size · 0x60`, plus `(4 − size) · 0x60` below 4.
That lands on tile `4x + 2` for every size up to 5: a Fort, Castle, Fortress or Redoubt is 5×5, `0x1e0 / 0xc0`
truncates to 2. The Red Fort is 8×8 (`buildingrules.xml`), so its site is `cell · 0x300 + 0x300`, tile
`(4x + 4, 4y + 4)`: the next cell's corner. At a city radius's edge one of the two tiles is marked and the other
not, so the halving falls on one side only, in either direction.

**The value diff, on run1967's packet (logger frame 22560).** Taking `0xff − val` off each score (the last three
digits) leaves the pre-score. Every one of the seven is exactly a factor of two apart:

| call (who, near) | cell | ours before | theirs | `0xff − val` | pre-score ours / theirs |
|---|---|---|---|---|---|
| 0, 2000 | (51, 49) | 1746 | 996 | 246 | 1500 / 750 |
| 1, 2000 | (39, 9) | 2248 | 1248 | 248 | 2000 / 1000 |
| 1, 2007 | (20, 13) | 17748 | 35248 | 248 | 17500 / 35000 |
| 1, 2023 | (38, 24) | 20221 | 10221 | 221 | 20000 / 10000 |
| 2, 2000 | (6, 44) | 25252 | 12752 | 252 | 25000 / 12500 |
| 2, 2009 | (14, 50) | 2751 | 1501 | 251 | 2500 / 1250 |
| 2, 2022 | (14, 34) | 15253 | 7753 | 253 | 15000 / 7500 |

With the centre tile read, all seven lists agree entry for entry, and the compare counts agree too (who 0 near 2000
had 41 against 35; who 2 near 2022, 31 against 32). `row_136_s_candidates_on_run1967` moves **889 → 896 of 903**.
The 7 left are `t` 418's, unfinished in theirs (5008a).

**The hypotheses killed.** The owner test (`/2` against `×8`/`×4`, `006e2177`–`006e21a7`) is a factor of 16 or 8,
never 2, and its arm is ours as theirs. `is_fort`'s lineage holds: the arm is the no-city one, which only a fort
type enters, on both sides.

**What a diff backs**: the seven calls, on every gate with the tables on disk. **The killer**:
`a_wide_fort_s_city_radius_is_read_at_the_cell_s_centre` (`crates/sim/src/cities_tests.rs`), an 8×8 Fort-lineage
type whose first candidate's centre tile alone, then its site tile alone, carries `CITY_RADIUS`. Through
`tools/mutate.py` with `cand.tile()` read again, it goes red (755 against 505, the worlds swapped).

**What is not established.**

- Whether a whole game moves: no captured game is known to place a Red Fort through this arm where the two tiles
  differ. The lane gate's held-out and battery floors are the check; its verdict is the journal's.
- The Airbase (5×9) is the other shipped type whose site leaves the centre tile on one axis, but it is its own
  lineage root (`AIRBASE`, `Ident::Airbase`), never `is(0x1bb)`, so it does not enter this arm.

### 22.2 The packets past run1967, and `t` 418's fault (item 5011)

**The walks.** `candidates::Walk` walks a held word's and a melee's packets from the lobby's built start
(`Walk::Built`, `packets::built_to`, the walk `packets::walk_built` holds the twelve lines on, the melee's script
staged) and a chapter's from its script's built start (`Walk::Chapter`, `golden::walk_script_built_to`). The
packets are the ones the packet tests hold: 87 words' (`packets::WORD_WALKS`), 7 chapters'
(`CHAPTER_WALKS`) and 12 melees' (`MELEE_WALKS`), 106 in all, one walk a game, eight word shards
(`word_packets_0` to `_7`), `chapter_packets` and `melee_packets`. A game whose walk's draws part from its trace
before its last packet is red: that is the lane's stop, never a count. On the base, all 106 walked with no parting,
and `RON_CANDIDATES_CALLS=1` wrote 66,951 calls, 258 to 1,161 a packet.

**`t` 418's fault was the tool's** (parked 5008a). `t` 418 is the Camp. `BuildTypeData::calc_gather` opens a
function-local static's thread-safe guard at `0063aff7`: `mov edx, fs:[0x2c]` (the TEB's TLS array), then
`mov eax, [edx]` at `0063affe`, and compares the block's epoch `+8` with the guard word `0xee14a4`. The packet holds
the thread's TEB (run1967: `0x7ffc2000`, TLS array `0x117b18`), but its range (`0x7fde0000`, 2 MiB) overlaps
`callfn`'s own stack mapping (`0x7ff00000`, 1 MiB), so `load_into_unicorn` skipped it. `fs:` therefore read zeros,
and `[0]` faulted. `candidates.py` never runs on that stack, so it now writes the thread's TEB page over it from
the packet. The seven Camp calls on run1967 then reach the spiral's tail (24 compares, two return 1), and **every
one agrees with ours**: `row_136_s_candidates_on_run1967` **896 → 903 of 903**. On ch94p and ch95pkt the two
Camp calls each go from unfinished to agreeing: 256 → 258 of 258.

**The tables are re-run, not re-taken.** A call that never faulted on `fs:` never read the TEB, so its list
stands. Only the calls written `before-tail` were run again with the fixed tool and spliced into their tables.

**The Oil Well's arm compares nothing, so its site is read** (`t` 421, `param_1 == 0x1a5`, `006e1730`–). With the
TEB loaded, 59 Oil Well calls on 21 packets still stopped before `006e25d9`: in `TerrainOut::prep_terrain_lighting`
(`0085c01d`) or at the unstubbed `_itow_s`, both under `Objects::init_build` at `produce_building+0x18a8`. The arm walks
the leader's oil patches, turns a sea patch's well into a platform (`param_1 = 0x1a6`), and calls `init_build`
without passing the spiral's tail. Its list is empty on both sides, which agrees vacuously. So `candidates.py` now
also hooks the call at `006e2ca3` and writes `site t x y` from its stack arguments (`(who, t, x, y, 0, -1)`). Reaching
it counts as the tail. Ours records the same `(tree id, x, y)` where `Sim::produce_building` calls `init_build`
(`compares::place`, read by `compares::take_site`). A call **agrees** when its lists are equal and, where the table
names a site, the sites are equal too. **All 59 placed wells went in as `t` 422, the platform, and ours placed each
one at theirs' site.** Through `tools/mutate.py`, ours' site moved one unit in `x` turns all eight word shards red,
with exactly 59 sites parting.

**The count, over every packet a whole game holds: 67,853 of 67,854 calls agree** (`candidates::TOTAL`; 106 packets
in `candidates::PINNED` and run1967's row; `every_held_packet_s_candidates_are_pinned`). No walk parted from its trace.
After the TEB and the site, no call in theirs stops before its list is whole.

**The one parted call, a leaf for minting.** run1166 (the Russian Modern word's packet, logger frame 3920), who 1,
`t` 422 (the Oil Platform), `near` `1/2015`, escrow 0. **Theirs** makes one compare, cell (41, 58) at score 1334, then
stops in `init_build`, having placed. **Ours** makes no compare and places nothing. Of 1,052 Oil Well and Platform
calls over all the packets, this is the only one whose platform reaches the spiral's compare in theirs. Which of
ours' gates refuses (41, 58) is not read. A direct call with `t` 422 may also be one the callers never make (the
well's arm converts in place), so whether any game reaches it is open too.

**What a diff backs**: every pinned packet's count and the total, on every gate with the tables on disk. The site
comparison has failed once on purpose (above).

**What is not established.**

- Every other tool that builds `step4.py`'s machine (`step4.py`, `difftest.py`) has the same zero TEB. A packet
  run that reads `fs:` faults or reads zeros there. Only `candidates.py` is fixed.
- The site of every other call: only the 59 calls re-run after the site hook carry a `site` line. Every other call
  is held by its list alone, which fixes its site except where the arm's slide or tail moves it.
- ~~run1166's platform call: which gate of ours refuses (41, 58).~~ The score's gather arm, a stub that found
  nothing: §22.3.

### 22.3 The Oil Platform's gather arm, and run1166's one compare (item 5012)

**The gate was the score's own arm, not a site test.** `produce_building`'s spiral reaches the scoring of a
gather-scored type in three arms. `local_60 == 0` adds `0xff − val`. `0x1a2`, the woodcutter, scores by its slot
count. Every other type takes **the gather arm** at `006e22d4`–`006e23ac`. The well's arm skips the spiral, so the
gather arm's one type is the Oil Platform (`0x1a6`). Ours carried that arm as a stub that found nothing
(`found = false`), so every platform cell that passed every site test broke before the compare. run1166's (41, 58)
was the one cell over all 106 packets that reached it.

**The arm, from the listing.** It calls `World::gather_at@006b07f0` with its fifth argument 0 (the neighbourhood:
flat goods off the centre, the others summed over the cell and its eight neighbours and doubled; `docs/AI.md` §24.4).
Then for each good `g` in `0..6` (`edi`, `006e22f3`–`006e2383`):

1. skip if the amount is 0, if the good is flat (`GoodType` vslot `+0x94`, `is_flat`), if
   `LeaderData::type_avail(g, 1)` is 0, or if `BuildTypeData::get_good` of the type is not `g`;
2. otherwise the call has **found** (`edx = 1`, `[ebp-0x38]`), and
   - `econ[g] & 8` (`LeaderData +0x450`): `plenty += amount` (`[ebp-0x7c]`);
   - else `w1 += Leader::get_need(g) · amount` (`[ebp-0x44]`, from 1; `get_need@006cdc80` is 0, 4, 3, 2 or 1 by the
     bits 8, 1, 2, 4 in that order);
   - either way `score *= amount²`.

Nothing found jumps to the step (`006e2394` → `006e25b5`), with no compare. Otherwise
`score = (score + plenty) · w1` (`006e239d`), and the compare at `006e23e7` follows.

Ours (`crates/sim/src/ai/ai_place.rs`, the `else` of the gather scoring; `get_need`) reads `World::gather_at(cell,
false)`, `good_is_flat`, `Holdings::available` (every cost path's `type_avail(g, 1)`), `gather_good` and the leader's
`econ`, in that order. The arithmetic is `i32` wrapping, as `imul` is.

**The value diff.** run1166, logger frame 3920, who 1, `produce_building(422, 1/2015, 0)`:

| | compares | site `(t, x, y)` |
|---|---|---|
| theirs (`candidates.py`, the call re-run with the site hook) | (41, 58) at 1334 | (422, 31872, 44928) |
| ours, before | none | none |
| ours, after | (41, 58) at 1334 | (422, 31872, 44928) |

1334 is `(333 · 2² + 2) · 1`. The cell is more than four from the anchor and has no friends (333). Oil's
neighbourhood amount is 2. `econ[OIL]` carries the `8` bit, so the amount goes to `plenty` and `w1` stays 1.
The site is the cell padded for a 2×2: `41 · 0x300 + 2 · 0x60 + 2 · 0x60`, and the same for 58.

**The count: run1166 644 → 645 of 645, the total 67,853 → 67,854 of 67,854** (`candidates::PINNED`,
`candidates::TOTAL`). Every one of the 106 packets is whole. `run1166_s_oil_platform_is_scored_by_its_oil` holds the
call's list and site to theirs' values. The mutation that drops the `plenty` term turns it red (the journal).

**No game moves.** The call is the instrument's, made on a clone. Whether any caller passes `t` 422 directly in a
game is still not read (§22.2): the well's arm converts in place, and it never reaches this arm.

**What a diff backs**: the `plenty` path, on run1166's one call, and the neighbourhood sum of `gather_at` for oil
on that cell (2).

**What is not established.**

- The `w1` path (`econ[g] & 8` clear, `get_need`) is read from the listing and has no diff. No packet's platform
  cell reaches it.
- `type_avail(g, 1)` is ours' `Holdings::available`, as every cost path reads it. A call where the two would part is
  not known.

## 23. Our walk's coverage: the sim's lines no whole game executes (item 5009)

**The measure** (DECISIONS 172 §4). It builds no rule. `tools/walk_coverage.py <install>` builds rondata's lib tests
under `-C instrument-coverage`, in a target directory of their own under `$TMPDIR`, never the gate's. `llvm-tools`
is earned in `rust-toolchain.toml`: `llvm-profdata` and `llvm-cov` at the compiler's own LLVM. The tool runs the
eighteen tests that walk the headline's 88 whole games and nothing else: the ten batteries'
`*_held_out_games_score_as_pinned` (80 rows), the Mesa game, the demand's game to its end (run1691), the four live
windows (short, long, combat a and b), the minted game (`our_lines_part_from_the_hook_s_on_their_first_frame`, run1578's
24,000 frames beside run1577's 120 of the same file), and the sample against run1662's hook. It merges their profiles
and reads `llvm-cov export` over `crates/sim/src`. The sim is a dependency of that binary, so its `#[cfg(test)]` code is
not compiled in: the count is the sim less its tests. The pin is
`diff::walk_coverage::tests::our_walk_s_coverage_is_as_pinned`, ignored, run by the tool on the report it writes.

**The instrumented walks are the plain ones.** Each of the eighteen asserts its game against the plain walk's pin, and
the tool stops on a red test, on any `skipping:` line, or on a battery row count other than 80. On `d0062887e`'s
build: exit 0, `18 passed`, 80 `HELD OUT row` prints, no skip, in 7,720 s on four threads.

**The count** (`WALK_COVERAGE`, `WALK_FUNCTIONS`): **79,682 of 95,756 lines executed (83.2 %)**, these being lcov's `DA`
rows, which are `llvm-cov`'s line count. Of 8,549 functions, 7,437 are entered and 1,098 never are (10,378 lines).
A function here is a body `llvm-cov` maps whose `fn` the source names; closures fold into the function around them.

**The list by function** is the tool's `report.txt` (each file's count, then each function with a line no walk runs:
`never` or `part`, the lines missed of its lines, and its class), with `report.json` beside it. Both come from this
crate's own source, so nothing from the install is in them; they are re-made on demand, not filed. The classes are
read off each function's name, by its uses across `crates/*/{src,tests}`. Only a call or a path counts as a use (`name(`,
`.name(` for a method, `::name`), with comments, string literals and `#[cfg(test)]` code set apart. A function never
entered whose every caller in the sim's own code carries one of the classes below takes it too (a fixpoint).

| class | functions | lines no walk runs | what it is |
|---|---|---|---|
| `seam` | 46 | 570 | a `SEAM` note or `seam!` on the missed lines: where this crate knowingly takes another path |
| `const` | 2 | 75 | a `const fn` only `const` items use (`move_289`, `move_441`): the compiler runs it, no walk can |
| `dead` | 17 | 65 | no use anywhere: `compute_region_territory`, `order_building_attack`, `epoch_base`, `site_value`, `goods_near`, `needs_city`, `order_garrison`, `pop_value` (the free fn; the trait method of that name is live), the four `*_order_is_pathed`/`_fleeing` flag reads, `at_least_military`, `TypeDef::preqs`/`jump`, … |
| `outside` | 61 | 2,094 | used only by another crate: the survey's `Tuning::ron_slots` (1,031 lines), the six map scripts' `make_continents` the mapgen diff walks, `observe_*` the client reads, the type-index predicates |
| `sweep` | 193 | 3,273 | used only by tests: the emulator sweeps' `*_view` ports (`action_spell_steps`, `is_castable_steps`, `action_gather_steps`, `type_calc_gather_steps` with its arms, `take_damage_view`, …), and Phase 1's free `supply::in_supply`, `reload_frames`, `attrition::resistance`, `take_damage` |
| `reading` | 2,134 | 9,997 | everything else: an arm of a function a walk entered, or a function the walk's own code calls on a path no game took |

**The `reading` lines by module, and what would reach them** (the order or lobby is read off the functions' names and
their documents; none of it is walked):

| module | lines | never entered (lines) | the largest never entered | the lobby or order that would reach it |
|---|---|---|---|---|
| `ai` | 1,639 | 79 (516) | `scenario_add_unit` 71, `produce_upgrade` 48, `group_action_transport` 30 | a scenario's added units (cut from v1); a computer that queues a unit upgrade; a water map where the computer ships an army |
| `groups` | 1,559 | 163 (926) | `action_form_steps` 92, `redo_patrol_order_steps` 49, `action_board_ship_steps` 36, `action_repair_steps` 36, `group_action_patrol` 34, `action_trade_steps` 30 | the orders no battery's `kinded_rule` holds: the formation buttons, patrol, board ship, repair, trade |
| `cities` | 1,012 | 102 (364) | `find_town_at` 22, `finish_arm` 21, `reprice` 21, `town_up` 14, `queue_disband` 10 | a person's town upgrade and a queued unit disbanded from its building; a rival wonder's refund arms past row 133's |
| `leaders` | 794 | 45 (536) | `attack_terms` 42, `dow_price_from` 38, `alliance_asked` 36, `set_leader_levels` 36, `process_taunt` 32, `resign` 31, `treaty_and_hires` 31 | a lobby of three or more seats with an alliance asked and terms offered (4996a's allied game), a resign, a taunt, a game ended by its victory condition |
| `orders` | 748 | 80 (322) | `kill_group_move_steps` 32, `add_patrol_order` 24, `group_member_walk` 16, `strafe_cargo` 10 | patrol; a group move killed mid-walk; a strafe with cargo |
| `air` | 679 | 51 (450) | `group_action_launch_flight` 91, `launch_move` 40, `group_action_launch_patrol` 39, `train_first_point` 37, `group_action_recall_buildings` 31, `has_nuke` 20 | an Airbase's aircraft launched by a person's flight or patrol order and recalled; a nuke in a leader's hand |
| `movement` | 604 | 37 (350) | `scan_colliders` 88, `birth_come_out` 31, `same_group_soft` 27, `soft_collision` 22 | `scan_colliders` is the old collision walk, run by `RON_COLLIDE_PROBE`'s watch (`sweep_verdict`) alone; a unit born where its come-out cell is held |
| `units` | 581 | 55 (180) | `eject_hangar_now` 28, `set_guy` 14 | a hangar ejected (an Airbase or carrier lost with aircraft inside) |
| `combat` | 503 | 46 (187) | `cruise_control_points` 36, `cast_sabotage_building` 19, `animal_is_seen` 8 | a cruise missile launched; Sabotage on a building; a hunt on an animal first seen |
| `mapgen` | 390 | 7 (79) | `evict` 24, `is_near_ocean` 24 | arms of the map scripts the 88 games' maps do not take (the mapgen diff walks them on the fifteen maps) |
| `economy` | 316 | 23 (91) | `seed_new_rares_from_fog` 17, `reveal_fog_goods` 10, `unpay` 7 | a rare good revealed out of the fog; a refund |
| `spells` | 260 | 20 (143) | `cast_entrench` 44, `group_action_stop_spell` 16, `cast_civilian` 10, `cast_to_arms` 9 | Entrench (Marines), a spell stopped by a person, the bell's To Arms |
| `tech` | 213 | 14 (116) | `lose` 39, `is_ultimate_preq` 12, `cheat_resource` 12 | a tech lost (a library or the capital taken); the console's resource cheat |
| `command` | 152 | 31 (152) | `group_action_move_to` 13, `group_action_launch_flight` 11, `add_move_order` 10 | the client's command entry points; the walks' orders arrive through rondata's input pump instead |
| `setup` | 99 | 31 (99) | `scenario_add_unit` 9, `farm_add_animals` 3, `claim_oil_from_owners` 3 | a scenario's start (cut from v1) and the start arms no lobby took |
| the rest | 637 | 47 (390) | `observe_fog` 43, `reseat_animal` 14, `checksum::world::scalars` 19, `supply::find_general` 5 | the client's fog view; an animal reseated; the world line's scalars outside the twelve |

**What it says.** One line in six of the sim runs in no whole game. Of those 16,074 lines, about two in five are
accounted for: a seam, compile time, dead, another crate's, or a sweep's port (6,077 lines). The other 9,997 are rules
written from a reading that no game's checksum has diffed. **The sweep class is a finding in its own right**: 193
functions, 3,273 lines, are ports an emulator sweep holds against the original, and the walk runs a second
implementation of the same mechanic beside them. `type_calc_gather_steps` and its arms are not what the game's gather
rate calls, and `action_form_steps` is reached only from a formation order. A sweep's verdict says nothing of the
walk's own copy.

**What is not established.**
- The classes are by name. A common name (`new`, `get`, `of`) reads as used and leans to `reading`. A function called
  only through a trait object or a function pointer passed bare reads as unused. Read each `dead` row before deleting
  it.
- A `part` function's missed lines are all classed `reading` unless a seam stands within three lines above them. A
  `debug_assert`, a defensive `return` or a probe's arm (`RON_COLLIDE_PROBE`'s `sweep_verdict`) is not set apart.
- The reach column is read off names and documents, never walked. No lobby was minted to prove any row of it.
- Coverage is of our walk only. The original's coverage of the same games is `docs/ORACLE.md`'s function grain
  (DECISIONS 172 §5), and no line here is matched to a function of the original.

**Coverage of this section.** The count and the walks' agreement are diff-backed: each of the eighteen tests asserts
its game against the original's checksums, and the pin reads the report. The classes and the reach column rest on
the tool's name reading alone.

## 24. Parity held out, twelfth: rows 11 to 151, declared as the eleventh (item 5019)

**The rule** (DECISIONS 172 §2): rows 11, 31, …, 151 of the order `Start:` counts, residue 11, which no battery has
used (the taken residues are 0, 1, 3, 5, 6, 8, 10, 13, 15, 16 and 18), with the eleventh's seats, team, length and
human (§20): each file closes on 24,000 (`TWELFTH_FRAMES`), thirty-nine rounds to 23,400, the nineteen kinds twice,
and each round on `600 r +` 6, 8 and 10 a building placed, a unit queued and a technology researched
(`building_rule`, `building_orders`), read off each row's built start. Nothing in the rule changes; only the rows.

**Why residue 11.** It pairs with the eleventh's 1 as the second's 10 paired the first's 0, and on its print all
eight lobbies hold two seats, so every row takes the eleventh's added computer and no added nation is already
seated on its row. It reaches starting ages the eleventh did not: the eleventh began in ages 0, 3 and 4; the
twelfth begins in 0, 2, 5, 7 and 8 (Medieval, Industrial, Information and all-tech starts), so its human's panel
offers buildings, units and technologies no earlier battery's human was given.

**The seats.** The eleventh's, which are the tenth's: tribes 20, 21, 22, 23, 11, 17, 17 and 0; on rows 11, 51, 91
and 131 the human and the added computer are team 0, and on rows 31, 71, 111 and 151 the two computers are team 1.

| row | first capture | `MAP_STYLE` | `DIFFICULTY` | ages | unit `0` | crew | builds | trains | researches |
|---|---|---|---|---|---|---|---|---|---|
| 11 | run1025 | 14 | 0 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 31 | run1154 | 7 | 3 | 5..5 | Commando, TI 73 | 12 | 39 | 39 | 28 |
| 51 | run1255 | 18 | 5 | 0..1 | Scout, TI 69 | 12 | 39 | 39 | 29 |
| 71 | run1330 | 14 | 5 | 2..2 | Explorer, TI 71 (slot 1's Korean, TI 72) | 12 | 39 | 39 | 28 |
| 91 | run1392 | 14 | 4 | 2..2 | Explorer, TI 71 | 12 | 39 | 39 | 28 |
| 111 | run1488 | 14 | 3 | 7..7 | Elite Special Forces, TI 77 (slot 1's Spanish, TI 78) | 12 | 39 | 39 | 32 |
| 131 | run675 | 7 | 5 | 8..7 | Elite Special Forces, TI 77 | 12 | 39 | 39 | 4 |
| 151 | run979 | 14 | 2 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |

The crew are Citizens (TI 50); the camp is `0/2001` (building type 4) on every row. Every row places on all
thirty-nine rounds and trains on all thirty-nine (the Market's `0/2006`, Caravan TI 59 and Merchant TI 61 round
about; unlike the eleventh's row 1, row 11's start holds a Market). The research is the Library's, `0/2005`; a start
held to its age runs out at 28 (31, 71, 91), row 51 (ages 0..1) at 29, row 111 at 32, and row 131, which starts
with every age's research, at 4.

**The declaration is item 5019's first commit**: `HELD_OUT_TWELFTH_ROWS`, `HELD_OUT_TWELFTH_SEATS`,
`HELD_OUT_TWELFTH` and `HELD_OUT_TWELFTH_HUMANS`, held by
`the_twelfth_held_out_eight_are_the_rows_the_rule_names_seated_and_building` (`RON_HELD_OUT_PRINT=12` prints both
tables); the orders by `the_twelfth_s_orders_are_the_tenth_s_and_a_build_a_train_and_a_research_a_round`, the
eleventh's body. The battery `TWELFTH` is `run1994 + k`, off `SPENT`, on `BATTERIES`, with its seam walk
(`held_seams.rs`) and an empty `FALLBACK` row; `tools/repin_held.py` takes residue 11 (`SCORES_TWELFTH`). No
`item5019-*` file existed before it. Its rows are taken sums alone, one game at a time, each waited on, and all eight
pinned as found before a leaf is built off one (DECISIONS 170 §4).

**As found** (item 5019; `SCORES_TWELFTH`, each row its run's `docs/RUNS.md` section). The frame a row first parts
on, and the round it sits beside, is a booking's frame, not a reading: no row is read until all eight are pinned and
minted (170 §4). A round `r`'s research is on `600 r + 10`.

| row | run | start age | the original's last frame | lines whole | first parting |
|---|---|---|---|---|---|
| 11 | run1994 | 0 | 24000 | 12 | **whole, 24,001 of 24,001** |
| 31 | run1995 | 5 | 3893, ended early | 12 | **whole, 3,894 of 3,894** |
| 51 | run1996 | 0 (ages 0..1) | 8811, ended early | 11 | groups 7156 (8,805 of 8,812 agree; seven states part and it rejoins), 546 states after round 11's research |
| 71 | run1997 | 2 | 5422, ended early | 12 | **whole, 5,423 of 5,423** |
| 91 | run1998 | 2 | 7027, ended early | 3 (walls, items, goods) | units and guys 6869, 259 states after round 11's research; ammo and deaths 6870, world 6871, builds 6876, leaders 6883, groups 6909, cities 6910 |
| 111 | run1999 | 7 | 4673, ended early | 12 | **whole, 4,674 of 4,674** |
| 131 | run2000 | 8 (all-tech) | 8831, ended early | 1 (walls) | units 2098, 288 states after round 3's research; groups, guys, world and leaders 2099; ours holds `game_over` from 8704 |
| 151 | run2001 | 0 | 12752, ended early | 12 | **whole, 12,753 of 12,753** |

**Five of eight whole** (`HELD_OUT_TWELFTH_LINE` (5, 8)): rows 11, 31, 71, 111 and 151. **Seven of the eight end
before 24,000, by the original's own close** (the receipt's `ended_early` under `--allow-early-end`), against one of
the eleventh's eight; only row 11 plays the length. Each was pinned with its `last` before it was scored. A whole
early row agrees on every state the original dumped; **whether our walk ends the game on the same frame is not
compared**: on the five whole rows ours holds no `game_over` inside the window (`over` None), and the state after the
original's last is not dumped. Why the original closes each game is not read (parked 5019a).

**At the item's merge** (`2b2ca1cb9`, the integration branch with items 5020 and 5024 to 5027) **row 51 is whole**:
groups 8,805 → 8,812 of 8,812, the parting on 7156 gone (`SCORES_TWELFTH[2].moved`; which landing moves it is not
bisected). The twelfth reads **6 of 8** (`HELD_OUT_TWELFTH_LINE` (6, 8)); rows 91 and 131 stand as found.

### 24.1 Row 91: a walk over an attack reads the order's target (item 5029)

**The take**, run2007: row 91's file (`item5019-row091-24000.rcx`) to 7,028 with every line's ranges from frame 6865
(`RNG_MASK=0xfff`, `RNG_FROM=6865`; DECISIONS 173 §4). **The first take under `RNG_FROM`**: 516 s on the pool's lane
1, the original's own close on 7027, and a record of 262 MB where run2003's, written from frame 0, was 2.7 GB to
6,257.

**The value diff** (`print_ranges … 6866 6869`): 6866 to 6868 whole; on 6869, twelve ranges, every one of them on one
unit: who 2's units record 132, the Spy `2/132` (`TY` 8, `TI` 58, land, army 3, the added computer's), and its
figure.

| state | record | field | ours before | theirs = ours now |
|---|---|---|---|---|
| 6869 | units 132 (`2/132`, Spy, TI 58) | `x`, `y` | 17461, 29181 | 17446, 29163 |
| 6869 | units 132 | `orders_x`, `orders_y` | 17461, 29181 | 16776, 28296 |
| 6869 | units 132 | `angle`, `dest_angle` | −452198400, −452198400 | −451739648, −454098944 |
| 6869 | units 132 | `path.length` | 1 | 2 |
| 6869 | units 132 | the order list | Attack, AttackTo | MoveTo (16776, 28296), Attack, AttackTo |
| 6869 | guys of 132 | `last_speed`, `stopped` | 0, 1 | 24, 0 |

The units line on 6869 read ours 1701475670 against theirs 2668466746. The solve's 510 changed records were the
frame's ordinary motion; the one record that parted is this Spy.

**The direction: ours acted.** On 6868 the Spy heads a `MOVE_TO` toward (16776, 28296), `off` (648, 648), with an
`ATTACK` on who 1's Crossbowmen `1/181` (uid 237, alive, 90 of 90) as its action. Both were queued after its
group's attack hand-off cleared its orders on 6862 (the probe's stack); who queued the walk is not read. Ours' `kill_order` probe (one commit, reverted whole) named `do_move` → `repath` on 6868; theirs
keeps the three orders and its path and steps on.

**The rule.** `Unit::do_move@005f7b30` with an `ATTACK` action calls `update_action` (`5f7eb1`), the action's vslot
`+0x50` (`5f7eba`), and tests that answer's `(ox, whom, uid)`: both non-negative, `objects[whom][ox]`'s `flags & 1`,
and its `uid` (`5f7ec2`–`5f7f11`). A target that fails sends a walk within `vector_dist` `0x480` of its goal to
`repath` (`5f8221`–`5f8261`). Ours asked `combat.target`, the unit's copy, which an order queued behind a walk never
writes: it read `None` from 6863 to 6868 while the action held `1/181`. On 6868 the Spy stood at `vector_dist` 1150
from its goal, two inside `0x480`, so ours repathed and theirs walked on. The gate is now
`Sim::action_target_standing` (`TargetOrder::target_exists`, item 4793), the order's triple, and the arms below it
read that target. Item 4771 made the same correction for a captain's reads.

**And the retarget's compare is the order's too.** The first gate on the gate's fix was red on the sixth's row 93
(run1792, whole → units 4838; fourteen of row 93's leaf tests on run1799). On 4837 its Volksgrenadiers `1/61` (TI
109) heads a walk over an `ATTACK` on `2/79` (uid 117) while `combat.target` reads `2/96`. With the copy as `t`, the
captain's retarget had called `change_target(2/96, c)` and popped the walk, which theirs does too. With the order's
`2/79` as `t`, ours' `change_target` compared `old` with the copy, missed, and the walk went on.
`Unit::change_target@005e36c0` compares the action's own `+8`/`+0xc` (vslot `+0x3c`) with the pair it is handed,
and ours now does the same. Row 93 is whole again. `tools/mutate.py`, with the copy compare restored, scored
`mutation: held — zsh exited 101` over `row_93_s_`, with 14 of 33 tests red.

**Tests.** `combat::fight::tests::a_walk_over_an_attack_reads_the_order_s_target_not_the_copy` clears the copy and
puts the walk's goal three tiles off. A living target keeps the walk, and a dead one pops it.
`tools/mutate.py`, with the gate reading `combat.target` again, scored `mutation: held — zsh exited 101` over
`combat::fight::tests::`, and the killer was the only test that failed.

**The score.** Row 91 is whole: every line 7,028 of 7,028, up from 3 lines whole (walls, items and goods); units and
guys 6,869 → 7,028 (first 6869 → none), ammo and deaths 6,870, world 6,871, builds 6,903, leaders 6,890, groups
6,909 and cities 6,910, each → 7,028 (`SCORES_TWELFTH[4].moved`). The twelfth reads **7 of 8**
(`HELD_OUT_TWELFTH_LINE` (6, 8) → (7, 8)). Row 131 scores as pinned (units 2098).

**What is not established.** Whether any other reader of `combat.target` in ours stands where the original reads
the action order. Two such readers have now been found on one game each. `moving.rs` keeps one more, the group-move
follower's in-range stop (`5e8611`), which this item did not read.

### 24.2 Row 131 from 2098: a group off the west edge keeps its goal (item 5030)

**The booking**: units first on 2098, 288 states after round 3's research; the solve (`units 2098`) fit no byte.
The take, run2009 (`docs/RUNS.md`): every line's ranges on 2094 to 2348 under `RNG_FROM=2094`.

**The value diff on 2098.** Every one of the 1,621 ranges differing on 2096..2100 is who 2's (the added computer,
Cyrus, tribe 23). Its army group takes an `AttackTo` on 2098 on both sides, and `orders_x`/`orders_y`, `dest_angle`
and every unit's position agree. What parts is the **path node**: each member's theirs less (1465, 1908), x clamped
at 0 in ours.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 2098 | units who 2 `o` 28 (BMP, TI 223, the group's leader #84, at (163, 34061)) | `path[0]` | (9, 33883) | (1474, 35791) |
| 2098 | units who 2 `o` 28 | `path.length` | 1 | 2, a leg at (696, 35016) |
| 2098 | units who 2 `o` 16 (Assault Infantry, TI 104) | `path[0]` | (0, 34826) | (299, 36734) |
| 2098 | units who 2 `o` 41 (BMP) | `path[0]` | (363, 34293) | (1828, 36201) |

**The direction**: both sides acted; ours moved the goal. `group_plan_path` (`docs/GROUPS.md` §6.7) plans from the
group's location, which a `QUEUE_NEW` move takes from `get_loc` because the leader's stack is clear: (−4, 33864),
one unit west of the map. `find_wpath@00688fc0` takes the start tile as `div_3_table[x >> 6]`, which is −1 there
(`div_3_table[−1]` is −1, `harness_tests::every_unit_is_born_snapped_and_a_negative_point_floors`), and its
pull-back walk asks `get_tregion` of the start and of the goal. Ours' `World::tregion_alt` answered an off-map tile
with no region, the regions differed, and the walk stepped the goal 2,405 back toward the start. Every member's
node is the goal shifted by its slot, so the whole army carried the same error.

**The rule.** `WorldData::get_tregion@006b52e0` never bounds-checks: the cell is `wdata[(ty >> 2) · xs + (tx >> 2)]`
and the tile `tdata[tile_xs · ty + tx]`, flat. Tile (−1, ty) is therefore the east edge's last cell and tile one row
up, and on this map that is the goal's land region, so the original does not walk. `World::tregion_alt` now reads
the same flat index (`World::flat_wrap`). A flat index outside the grid stays `None`, under a `SEAM`: that memory is
not the grid's.

**Tests**: `world::tests::get_tregion_off_the_west_edge_reads_the_east_edge_a_row_up` (sim). `tools/mutate.py`,
restoring the bounds check on the cell's x, printed `mutation: held — zsh exited 101` over `world::tests::`, with
the killer the only failure. On the build, `print_ranges … run2009/map-7 2096 2348` reads **0 ranges**.

**The score** (`SCORES_TWELFTH[6].moved`, `repin_held.py --row 131`): every line but walls (already whole) moves,
and none is made whole. Units 2,098 → 5,642, first 2098 → **4241**; groups first 4473; guys 4867; world 6015;
ammo and deaths 6017; leaders 6031; builds 6035; cities 6105; goods 6358; items 7322. Ours' `game_over` from 8704 is
gone. The twelfth stays at 6 of 8. The next word is units on 4241.

**What is not established.** The original's read of a flat index outside the grid, before cell 0 or past the last
cell, is not modelled. The other `tregion_alt` callers now read the wrap too. A caller whose original bounds the tile
first would not have, and none was audited one by one. The plain `World::tregion` still bounds.

**From 4241 (item 5037; run2010, ranges 4237 to 4491).** Two rules of `Unit::target_opportunity@005fffc0`; the
story is `docs/journal/2026-12-04-item-5037.md`.

| state | units record | field | ours | theirs |
|---|---|---|---|---|
| 4241 | who 1 `o` 100 (Assault Infantry, TI 104) | `orders.count`; front `order.type` | 18; 2 | 19; 10, on `2/76` |
| 4469 | who 2 `o` 108 (Rocket Artillery, TI 273) | `orders.count`; front `order.type` | 4; 10, on `1/137` | 3; 23 |

**A hit's answer goes in front whatever the list holds.** The tail's last line is `if (get_combat_stance() != 5)
add_attack_order(ox, who, QUEUE_FIRST, 0, 0)`; neither it nor `add_attack_order@005e5410` asks whether an `ATTACK` is
queued. Ours' `retarget` (the first reading) only re-aimed such a unit. **A ground attack is the activity.**
`AttackGroundOrder::vftable@00b49f1c`'s `+0x14` is `0041bff0` (`xor eax,eax; ret`) and its `+0x18` (`is_attack`) the
thunk `0048384b` into it, so `is_move_attack@0047ff00` answers 0, `get_activity@00608370` stops there, `on_duty@005fff70`
is 0 and the off-duty return is taken; the same zero shuts the action-is-an-attack arm (`6002f4`). `Order::is_move_attack`
is the predicate `on_duty` and `guard_activity` read; the seam `attack_action_no_target` is gone. Tests (sim):
`a_hit_pushes_an_attack_in_front_of_a_queued_one`, `a_ground_attack_is_the_activity_and_takes_the_unit_off_duty`.

**The score**: units first 4241 → **4866**; the row's first parting is groups on 4473 (record 64's `off_x`, `off_y`,
`curr_x`, `curr_y`). **Not established**: `AttackOrder`'s `+0x18` and the moves' `+0x14` are not read in the PE; the
Defensive arm's `QUEUE_NEW` on any empty list is not built (parked 5037a). From 4473: §24.2.1.

## 24.2.1 Row 131 from 4473: a prune of several leaves the old last entry (item 5039)

**The booking**: groups first on 4473, inside run2010's ranges (4237 to 4491), so no take. The story is
`docs/journal/2026-12-04-item-5039.md`.

**The value diff on 4473.** Both sides drop the same three members of who 1's army group 64 (list entries 36 to 38,
`o` 78, 79 and 80), so `num` 112 → 109 and `list` agree. What parts is the re-origin: every slot of `off_x` and
`off_y` is shifted by one constant, and `curr_x`/`curr_y` follow it.

| state | groups record 64 | ours | theirs |
|---|---|---|---|
| 4472 | `off_x[0]`, `off_y[0]` | 50, −24 | 50, −24 |
| 4473 | `off_x[0]`, `off_y[0]` | 75, −15 (slid by (−25, −9)) | 56, −35 (slid by (−6, 11)) |
| 4473 | `curr_x[0]`, `curr_y[0]` | 744, −3594 | 1698, −2675 |

**The direction**: both sides ran `refresh_group_order@00713a50` with the same taker. Theirs' units record shows it:
`1/158` (Advanced Machine Gun, TI 127, land) holds the group order, whose `oxx` goes 128 → 158 on 4473, with
`form_id` 110. (−25, −9) is `1/158`'s own entry 110 before the prune. (−6, 11) is the last member's entry 111
(`1/155`, Supply Wagon, TI 63, land).

**The rule.** `normalize@00711540` walks from the last member to the first. Each drop at `h` copies `a[i] = a[i + 1]`
while `i + 1 < num − 1` (`711624`) and leaves `a[num − 1]` alone, then `num −= 1`. After the three drops (38, 37,
36), entries 108 to 111 of the fixed arrays all hold the old entry 111. A `form_id` past the shortened list reads
that entry. Ours read the pre-prune entry at `form_id`, which is right only after one drop.
`fixed_after_prune` (`groups/group/query.rs`) now replays the copies on the pre-prune table.

**Tests**: `a_prune_of_several_leaves_the_old_last_entry_past_the_list` (sim). `tools/mutate.py`, reading the
pre-prune table again, printed `mutation: held — zsh exited 101` over `groups::group::tests`, with the killer the
only failure. On the build, `print_ranges … run2010/map-7 4237 4491` reads **0 ranges**.

**The score** (`SCORES_TWELFTH[6].moved`, `repin_held.py --row 131`): groups first 4473 → **6014**, agreeing 5,882 →
6,014. No other line or row moves. The row's first parting is units on 4866. The twelfth stays at 6 of 8.

**What is not established.** The replay covers the off table alone. `curr_x`, `curr_y`, `angles` and `list` past
the list are not read by any reader here. A `form_id` at or past the pre-prune `num` reads stale memory from an
earlier prune. That memory is not modelled, and the slot is skipped as before.

## 24.2.2 Row 131 from 4866: a patrol's look finds no site (item 5040)

**The booking**: units first on 4866, past run2010's ranges. The take, run2019 (`docs/RUNS.md`): every line's
ranges on 4862 to 5116 under `RNG_FROM=4862`. The story is `docs/journal/2026-12-04-item-5040.md`.

**The value diff on 4866.** Ten ranges, all on units record 95, who 2's `2/95` (TI 299, air, uid 153), a plane
whose `AIR_PATROL` (17) is returning to its home `2/31`. Its point, altitude and every other field agree.

| state | units who 2 `o` 95 | ours | theirs |
|---|---|---|---|
| 4865 | `orders.count`; front `order.type` | 1; 17, `returning` 1 | 1; 17, `returning` 1 |
| 4866 | `orders.count`; front `order.type` | 2; 16 (`STRAFE`) on who 1's `1/2076`, mandatory | 1; 17 |

**The direction**: ours acted. `do_air_patrol@005ea620`'s thirty-two-frame look runs for any patrol, returning or
not (`o` 95 + frame 4865 is 0 mod 32). It asks `ObjectsData::find_building_at` at the waypoint, (25536, 7872).
who 1's `1/2076` (TI 114) stands there, unfinished (`ever_seen_completed` 0). Ours found it and pushed
`add_strafe_order(…, 1, QUEUE_FIRST, 0)`; theirs found nothing.

**The rule.** `find_building_at@0065ab40` returns −1 unless the tile is on the map and its `TData` mask reads
`& 3 == 3` (a started footprint; `PLACED` alone does not open it). It then walks the nine cells round `tile >> 2`
and takes an object only if it answers vslot `+0xc` (`SubObjectData::is_active`, in use) and vslot `+0x4c`.
`Build::vftable@00b42174`'s `+0x4c` is `WallData::is_active@00472350`, `flags & 4`: construction finished
(`docs/CITIES.md` §1.2). The sweep `objects_data_find_building_at` holds both gates. Ours' `enemy_building_on_tile`
(`air.rs`) scanned every building and asked neither; it now asks both, in the nine cells' order.

**Tests**: `a_patrol_s_look_finds_a_finished_enemy_building_and_never_a_site` (sim). `tools/mutate.py`, dropping
`active`, printed `mutation: held — zsh exited 101` over `air::`, the killer the only failure; dropping the tile
gate, the same. On the build, `print_ranges … run2019/map-7 4862 5116` reads **0 ranges**.

**The score** (`SCORES_TWELFTH[6].moved`, `repin_held.py --row 131`): units first 4866 → **6014**, agreeing
5,643 → 6,014; guys 4867 → 6015, agreeing 5,645 → 6,015. No other line or row moves. The row's first parting is
units and groups on 6014. The twelfth stays at 6 of 8.

**What is not established.** Each cell's chain order (`WData +0x8`/`+0xa`) is taken as building order; two enemy
buildings in one cell covering one tile cannot occur, so no score rests on it. `valid_search(SEARCH_ENEMY)` is
taken as ours' `is_enemy`.

## 24.2.3 Row 131 from 6014: a dead head sorts behind its new captain (item 5046)

**The booking**: units and groups first on 6014, past run2019's ranges. The take, run2022 (`docs/RUNS.md`): every
line's ranges on 6010 to 6264 under `RNG_FROM=6010`. The story is `docs/journal/2026-12-04-item-5046.md`.

**The value diff on 6014** (state 6014 is frame 6013's end). Both sides lay out who 2's army group, record 130 (army
2/2, 42 listed), on frame 6013, and `order_num` 145 → 162 and `form_num` 43 → 42 agree. What parts is the record's
list and stamp, and who 2's `2/64` (Assault Infantry, TI 104, land, uid 231).

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 6013 | groups 130 | `list[3..5]`; `stamp` | 60, 64, 62; 5736 | 60, 64, 62; 5736 |
| 6014 | groups 130 | `list[3]`; `list[40..42]`; `stamp` | 60; 118, 180; 5736 | 62; 64, 73; 6013 |
| 6014 | units who 2 `o` 64 | `group` (`+0x80`) | 130 | −1 |
| 6014 | units who 2 `o` 73 | `path.length`; first node | 11; (15288, 23832) | 27; (16236, 22285) |

Every other member's `order.move` and path follow the layout's offsets. On 6013 the squad is `2/64 → 2/73 → 2/60`,
`2/60` dead and listed, `2/73` not listed (`o_up` 64, `group` −1).

**The direction**: theirs acted. The record's stamp 6013, the dead `2/60` gone and `2/64 → 2/73` at the end, `2/64`
naming no group: that is `Group::sort@00708090`, which `Form::categorize` runs first on every layout. Its walk takes
the first member that is no captain (`UnitData::is_captain`, `+0x8e >> 15`, `o_up < 0`) and whose captain is not the
last captain seen. That member is `2/60`, after `2/40`, and its captain up the chain is `2/64`. The sort then runs
`kill(60, 0)`, which as a follower's kill takes its captain `2/64` out and clears its `+0x80`, then `normalize`,
which drops the dead `2/60`, then `add(60, 0, const 1)`.

**The rules**, three, each red on its own:

- **A dead head linked behind the tail is no captain.** `Unit::close` hands a squad whose head dies to the figure
  below and links the dead head after the tail (`o_up` set). `2/60` had been the head of `60 → 64 → 73`. Ours' cache
  `Unit::captain` kept the head's `true`, so the sort never saw a follower. `relink_squad` now clears it.
- **`Group::add` climbs from a dead follower.** Its captain arms ask vslot `+0x18` of the object. A unit answers 1
  dead or alive (`Buffer::is_pending_load@0041e0e0`, a folded `return 1`). Only the role OR and the recursion to
  `+0x90` ask `is_active` (`+0x8`, `flags & 1`). So `add(60)` goes to `add(73)` and then to `add(64)`, which lists
  `2/64` and then `2/73`, writing no pointer. Ours' `seat_add` returned at once on a dead unit.
- **`finish_insert` lays each copy out over the record.** The attack that `2/108`'s group move hands off on 6013
  (`QUEUE_FIRST`) saves 17 copies. The loop at `0070e620` re-issues each to `this`, the record. The first copy's
  layout sorts it, and the other sixteen are laid out over the sorted 42. Ours' `SimInsert` held the list from
  before the sort. Every later copy saw a list unlike the seat's and took it for a stack copy (`stack_sort`, §27 of
  `docs/GROUPS.md`), laying out 40 (`form_num` 40 against 42). A seated record is now re-read before each copy.

**Tests** (sim): `a_squad_whose_head_died_is_sorted_behind_its_new_captain` and
`a_re_issued_copy_is_laid_out_over_the_record_the_last_one_sorted`. `tools/mutate.py` over `groups::group::tests`:
leaving the dead head a captain, `mutation: held — zsh exited 101`, both killers failing; `seat_add` returning on a
dead unit, the same; `SimInsert` keeping its list, `held`, the second killer alone. On the build, `print_ranges …
run2022/map-7 6010 6264` reads **0 ranges**.

**The score** (`SCORES_TWELFTH[6].moved`, `repin_held.py --row 131`): every line moves. Units first 6014 → **8719**,
agreeing 6,014 → 8,719. Groups 6014 → 8811, guys 6015 → 8720, world 6015 → 8764, ammo 6017 → 8732, deaths 6017 →
8810, builds 6035 → 8719, leaders 6031 → 8736, cities 6105 → 8736. **Items and goods are whole**, 8,832 of 8,832, so
with walls the row has three whole lines. No other row moves. The row's first parting is units and builds on 8719,
112 states before the original ends the game itself on 8831. The twelfth stays at 6 of 8.

**What is not established.**
- `seat_add` now lists a dead captain that is asked for directly, as the original's add would. No caller here asks
  for one: the sort re-adds only a follower.
- "A seated record" is still told from a stack copy by list equality at the insert's start (`SimInsert::seated`),
  as the layout's own `stack` test is. A stack copy whose list equals its parent's would be re-read as the record.
- The vslot `+0x18` read is the export's vtable name (`Unit::vftable@00b417d0`). The PE bytes were not read.

## 24.2.4 Row 131 from 8719: a building heads its cell above the search's eleventh unit (item 5050)

**The booking**: units and builds first on 8719, past run2022's ranges, 112 states before the original ends the game
on 8831; the solve (`units,builds 8719`) fit no byte. The take, run2024 (`docs/RUNS.md`): every line's ranges on 8715
to the original's close under `RNG_FROM=8715`. The story is `docs/journal/2026-12-04-item-5050.md`.

**The value diff on 8719** (state 8719 is frame 8718's end). On 8718 the two sides agree on every record. Who 1's
`1/236` (Assault Infantry, TI 104, land, army 9) heads an `ATTACK` on who 2's `2/247` (uid 496) over an `ATTACK_TO`;
`2/247` is gone, and on frame 8718 the unit searches again. Twelve ranges part on 8719 and 8720, all on that search.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 8719 | units who 1 `o` 236 | `near_o` | 99 | 2067 |
| 8719 | units who 1 `o` 236 | `order.target` (`ox`, `uid`) | 99, 240 | 2067, 593 |
| 8719 | units who 2 `o` 99 (Assault Infantry, TI 104) | `targeted` | 1 | 0 |
| 8719 | builds who 2 `o` 2067 (type 414, 10 hit points of 3,120 left) | `targeted` | 0 | 1 |

**The direction**: both sides searched; the candidates differ. The search is `find_nearby_target(…, 4608)` with flags
`0x20010`, centred on cell (21, 25). Ring 3 holds `2/99` (`attack_dist` 2462), which is who 2's first unit. Ring 4
holds ten more, and the tenth of them, the eleventh unit counted, is the Anti-Tank Missile `2/17` (TI 141) on cell
(22, 29). The building `2/2067` stands on that cell too, at the head of its chain: the dump's `up` −1, `down` 248,
`down_who` 2. The chain on (22, 29) is `2/2067`, then `2/248`, then `2/17`.

**The rule.** `Object::find_nearby_target@00648da0` walks each ring cell's `WData::down` and then each object's `down`.
That walk meets a building in its place among the units, and the stop on more than ten units scored can end it
inside a cell. Ours walked the cell's units (`Sim::cell_chain`) and appended the cell's buildings after them, which
the code named as a stated seam. So the search stopped on `2/17` before `2/2067` was ever a candidate. Theirs scored
the building first; it is nearer than `2/99` (`near_o` 2067) and it won. The search now walks `Sim::object_chain`,
the whole chain item 4098 holds, which the dump already diffs word for word (`up`, `down`, `down_who`, `up_who`, on
every unit and building). A unit on it passes `active` as before; a building passes the filter it passed before
(`struck`, or a city a capture can take).

**Tests** (sim): `a_building_heading_its_cell_is_met_before_the_ten_unit_stop`. `tools/mutate.py`, restoring the
units' chain with the cell's buildings appended, printed `mutation: held — zsh exited 101` over
`combat::fight::tests::`, with the killer the only failure of 177. On the build, `print_ranges … run2024/map-7 8715
8831` reads **0 ranges**.

**The score** (`SCORES_TWELFTH[6].moved`, `repin_held.py --row 131`): **row 131 is whole**, every line 8,832 of
8,832. Units and builds first 8719 → none, agreeing 8,719 and 8,818 → 8,832; ammo 8732, deaths 8810, groups 8811,
guys 8720, leaders 8736, cities 8736 and world 8764 → none. No other row of the twelfth moves. **The twelfth reads 8
of 8** (`HELD_OUT_TWELFTH_LINE` (7, 8) → (8, 8)).

**Where ours ends the game** (item 5035's question): the original closes on 8831, and ours holds no `game_over` in
the window (`over` None). Every state the original dumped agrees; the frame where the original ends the game is not
compared, and ours does not end it there.

**What is not established.**
- The four other walkers of the units' chain (`air.rs`, `combat/nuke.rs`, `combat/fight/delivery.rs`,
  `orders/jobs.rs`) take units alone. Whether any of the original's walks behind them meets a building first, and
  stops on it, was not read.
- A building whose chain cell differs from its point's cell is not modelled. The old walk matched buildings by their
  point's cell, and the chain threads them by the same point (`chain_slot`), so the two agree on every building here.

## 25. Parity held out, thirteenth: rows 17 to 157, declared as the twelfth (item 5031)

**The rule** (DECISIONS 173 §8): rows 17, 37, …, 157 of the order `Start:` counts, residue 17, which no battery has
used (the taken residues are 0, 1, 3, 5, 6, 8, 10, 11, 13, 15, 16 and 18), with the twelfth's seats, team, length and
human (§24): each file closes on 24,000 (`THIRTEENTH_FRAMES`), thirty-nine rounds to 23,400, the nineteen kinds
twice, and each round on `600 r +` 6, 8 and 10 a building placed, a unit queued and a technology researched
(`building_rule`, `building_orders`), read off each row's built start. Nothing in the rule changes; only the rows.

**Why residue 17, weighed against the twelfth's early closes** (parked 5019a). Of the sixteen rows the eleventh and
twelfth played, the eight that close early are seven rows held to one or two ages at `DIFFICULTY` 3 to 5 (31, 51,
61, 71, 91, 111, 131) and row 151, which runs every age from 0 at `DIFFICULTY` 2 and closed on 12752; every row
that played to 24,000 but three (41, 81 and 101, held to their ages) starts in age 0 and runs every age. Every
untaken residue holds four to six rows held to their ages, so no residue escapes them; what a residue can choose is
its rows that run every age. Five hold four (2, 4, 14, 17 and 19), 7 and 9 three, 12 two. **Residue 2 was printed
first and refused**: row 22 (East Meets West) has no unit `0` on slot 0, so `building_rule` names no human. Of the
other four, residue 17's sit at `DIFFICULTY` 0, 0, 3 and 3, 19's at 0, 0, 2 and 1, 14's at 0, 2, 1 and 3, and 4's at
3, 0, 5 and 2. Residue 17 and 4 alone each reach two starts the building human was never given: row 97 starts held
in the Modern age (6), and row 37 held in the Classical (1), where the eleventh's and twelfth's rows 41 and 51 began
in age 0 (14 reaches the Classical alone, 19 neither). Residue 17 was taken for the two new starts at the lower
difficulties. That the early closes follow the held ages is a count over sixteen games, not a reading of why the
original closes one.

**The seats.** The twelfth's, which are the tenth's: tribes 20, 21, 22, 23, 11, 17, 17 and 0; on rows 17, 57, 97
and 137 the human and the added computer are team 0, and on rows 37, 77, 117 and 157 the two computers are team 1.
Every row's lobby holds two seats, and no added nation is already seated on its row.

| row | first capture | `MAP_STYLE` | `DIFFICULTY` | ages | unit `0` | crew | builds | trains | researches |
|---|---|---|---|---|---|---|---|---|---|
| 17 | run1120 | 12 | 0 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 37 | run1197 | 7 | 5 | 1..1 | Scout, TI 69 | 12 | 39 | 39 | 28 |
| 57 | run1278 | 18 | 5 | 3..3 | Explorer, TI 71 | 12 | 39 | 39 | 28 |
| 77 | run1343 | 18 | 4 | 4..4 | Explorer, TI 71 | 12 | 39 | 39 | 28 |
| 97 | run1404 | 14 | 5 | 6..6 | Special Forces, TI 75 | 12 | 39 | 39 | 28 |
| 117 | run20 | 18 | 0 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 137 | run897 | 14 | 3 | 0..7 | Scout, TI 69 (slot 1's Iroquois, `takohs` TI 79) | 4 | 39 | 39 | 39 |
| 157 | run992 | 18 | 3 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |

The crew are Citizens (TI 50); the camp is `0/2001` (building type 4) on every row. Every row places, trains and,
held to one age, researches on 28 rounds, and on all thirty-nine when it runs every age.

**The declaration is item 5031's first commit**: `HELD_OUT_THIRTEENTH_ROWS`, `HELD_OUT_THIRTEENTH_SEATS`,
`HELD_OUT_THIRTEENTH` and `HELD_OUT_THIRTEENTH_HUMANS`, held by
`the_thirteenth_held_out_eight_are_the_rows_the_rule_names_seated_and_building` (`RON_HELD_OUT_PRINT=13` prints
both tables); the orders by `the_thirteenth_s_orders_are_the_tenth_s_and_a_build_a_train_and_a_research_a_round`,
the eleventh's body. The battery `THIRTEENTH` is `run2011 + k`, off `SPENT`, on `BATTERIES`, with its seam walk
(`held_seams.rs`) and an empty `FALLBACK` row; `tools/repin_held.py` takes residue
17 (`SCORES_THIRTEENTH`). No `item5031-*` file existed before it. Its rows are taken sums alone, one game at a time,
each waited on, and all eight pinned as found before a leaf is built off one (DECISIONS 170 §4).

**As found** (item 5031; `SCORES_THIRTEENTH`, each row its run's `docs/RUNS.md` section). As in §24, the frame a row
first parts on, and the round it sits beside, is a booking's frame, not a reading: no row is read until all eight
are pinned and minted (170 §4). A round `r`'s research is on `600 r + 10`.

| row | run | start age | the original's last frame | lines whole | first parting |
|---|---|---|---|---|---|
| 17 | run2011 | 0 | 24000 | 12 | **whole, 24,001 of 24,001** |
| 37 | run2012 | 1 (held) | 6031, ended early | 12 | **whole, 6,032 of 6,032** |
| 57 | run2013 | 3 | 24000 | 2 (walls, items) | units and guys 7362, 152 states after round 12's research; ammo 7536, deaths, groups, leaders and world 7546, builds 7561, cities 7619, goods 7907 |
| 77 | run2014 | 4 | 4213, ended early | 12 | **whole, 4,214 of 4,214** |
| 97 | run2015 | 6 | 24000 | 1 (walls) | ammo 3919, 309 states after round 6's research; units and leaders 3926, guys and world 3953, groups 3959, builds 3970, deaths 4154, cities 4176, goods 4208, items 5077; ours holds `game_over` from 13947 |
| 117 | run2016 | 0 | 24000 | 3 (walls, deaths, items) | units, groups and guys 11041, 231 states after round 18's research; world 11042, builds 11115, leaders 11139, cities 11151, ammo 11196, goods 11278 |
| 137 | run2017 | 0 | 24000 | 2 (walls, items) | units, builds, guys, leaders and world 22918, 108 states after round 38's research; ammo 22977, groups and cities 23033, deaths 23262, goods 23549 |
| 157 | run2018 | 0 | 24000 | 12 | **whole, 24,001 of 24,001** |

**Four of eight whole** as found (`HELD_OUT_THIRTEENTH_LINE` (4, 8); five since item 5041 made row 137 whole, §25.1, six since item 5042 made row 117 whole, §25.2; row 57 parts first on 7536 since item 5043, §25.3): rows 17, 37, 77 and 157. **Two of the eight end
before 24,000, by the original's own close**, against seven of the twelfth's: rows 37 and 77, both held to one age
at `DIFFICULTY` 4 and 5, both whole to the close. The weighing held for the four every-age rows, which all play the
length, and two of the four held rows play it too (57 and 97). Six rows play 24,000 against the twelfth's one, so the
battery compares 154,252 states against the twelfth's 75,417. Whether our walk ends the game on the
original's frame is still not compared on the two early rows (parked 5019a). The scores are the same on the
integration branch at `76059cf52` (the merge `2bb2543c9`); `AS_FOUND_BY_START_AGE` [(10, 21), (4, 19)] → [(12, 25),
(6, 23)].

### 25.1 Row 137 from 22918: a Raiding follower mirrors its captain's site at its ceiling (item 5041)

**The booking**: units, builds, guys, leaders and world part first on 22918 (run2017, sums alone), 108 states
after round 38's research; the solve fit no units, builds, guys or world record and one leaders byte (record 1,
`reg_buildings`, a coincidence: four leaders bytes part). **The take**: run2025, every line's ranges from 22914 to
23168 (`docs/RUNS.md`). `print_ranges … 22914 22918`: 22915 to 22917 whole on every line; on 22918, 56 ranges.

**The record and the direction: theirs acted.** On 22918 theirs' builds line holds one building fewer: who=2's site
`2/2033` (type 444, `Other#30`; placed 22864 at (19104, 21216), `job_counter` 500 of 200,000, `construct_hits` 6,
`damage` 6, `build_masks` 48), which agrees on 22917 and stands in ours. The leaders line says how it went:
who=1's `buildings_razed` 1 → 2, `hits_current_frame` 2 → 3 and `score_combat`; who=2's `buildings_lost` 1 → 2,
`damage_current_frame` 2 → 3 and `num_queued[444]` 2 → 1 — one more blow by who=1 than ours, through the ordinary
kill (`buildings_lost` steps, so not §17.2's disband). The world line's ranges are the footprint's cells and mask.

**The unit, named**: who=1's squad 49 → 50 → 51 (`o_up`/`o_down`, group 66), the Iroquois `IRQSPEAR` (TI 166,
land), stance 3 (Raid) on all three. The captain `1/49` has struck `2/2033` since before 22916; `1/39` and `1/40`
(TI 171) are mid-swing on it and strike nothing on 22918 on either side. On 22917 `1/50`'s attack on `2/1` (uid 7)
ends and its target dies. On 22918 both sides' `1/50` hold `ATTACK 2/2033 uid 100`, and the fields part:

| state 22918, units `1/50` | ours | theirs |
|---|---|---|
| `order.flags`; `in_range`, `ever_in_range`, `new_ord` | 0; 0, 0, 1 | 16; 1, 1, 0 |
| `recharging`; `unit_masks2` | 0; 144 (`0x10`, the frozen mark) | 32; 128 |
| guy `ox`, `cur_time`/`end_time`, `hold_attack`, `angle` | 1, 31/32, 0, 2101346304 | 2033, 0/33, 1, −181600256 |

Theirs' `1/50` took the site **into its existing order** and struck at once; ours searched. A probe (one commit
each, `200667c80` and `dc53e739a`, reverted whole) printed ours' stack: `do_attack_fight` → `find_new_target` →
`find_melee_target_headed` → `squad_head_add` → `add_attack_order` on 22917, a fresh order and the mark. The second
printed `fight`'s follower mirror refusing on 22917: captain `1/49`, its pair `(2033, 2, 100)` against the entry's
`(1, 2)`, `valid_target` yes, stance Raid, `is_in_range` **no**.

**The rule**: `Unit::fight@005fd4d0:165`–`:173` (COMBAT §44.2, §97) takes the captain's pair when `valid_target` passes
and `get_combat_stance() < 2` (`UnitData::get_combat_stance@00610a30`, the raw stance for a type with stances)
**or** the eight-argument `ObjectData::is_in_range@006486b0` from the unit's own point answers. Its head tests the
target's `flags & 1` and, for a unit, `is_on_map` — never the health. This crate asked `Sim::is_in_range`, whose
building slot also asks `health > 0`; `2/2033` sits at `damage` 6 of `construct_hits` 6, health 0. Item 4856 built
the same reading for `resolve_unit_collision`'s arm C (`is_in_range_struck`).

**The build**: the mirror asks `is_in_range_struck` (`crates/sim/src/orders/attack.rs`). Killers:
`a_raiding_follower_mirrors_its_captain_s_site_at_its_ceiling` (`crates/sim/src/cities_tests.rs`: a barracks site
at its ceiling, the health term refusing and the slot keeping it; the follower's order takes the site, `in_range`
1, `new_ord` 0) and `row_137_s_raiding_follower_strikes_its_captain_s_site_down_on_run2017` (rondata: run2017's
file to 22917, the site at 6 of 6 and `1/50` raiding; gone on 22918, the builds sum theirs' 864681705, ours as
found 379527698). `tools/mutate.py` with the health-gated form restored: held on each (`zsh exited 101`), the
killer the only failure of 301 `cities_tests::`.

**The value diff**: on 22918 the builds line is theirs' (864681705), and `print_ranges … 22915 23168` on the build
reads **0 ranges**. **Row 137 is whole**: 24,001 of 24,001 states on all twelve lines (`SCORES_THIRTEENTH[6].moved`,
`repin_held.py --row 137 --write`): units 22,918, builds 22,960, ammo 22,977, deaths 23,262, groups 23,064, guys
22,918, leaders 22,939, cities 23,055, goods 23,549 and world 22,953 → 24,001. The other seven rows score as pinned.
**The thirteenth reads 5 of 8 whole** (`HELD_OUT_THIRTEENTH_LINE` (4, 8) → (5, 8)) and joins `SPENT`, a row found
parted and whole now (DECISIONS 169 §10, 170 §3).

**What is not established.** The rest of this crate's `is_in_range` callers still ask the health term where the
original asks `006486b0` or `00648d70` (`is_in_range_at_margin`'s SEAM, parked 2051); this landing changes the
mirror alone.

### 25.2 Row 117 from 11041: a landed squad takes its barge's queued attack (item 5042)

**The booking**: units, groups and guys part first on 11041 (run2016, sums alone), 231 states after round 18's
research; the solve fit no units record (one gone against the state before, `(49, 1)`, 248 changed) and one groups
byte (record 133's `id..march[40]`, `order_num` 0 → 1). **The take**: run2026, every line's ranges from 11037 to
11291 (`docs/RUNS.md`). `print_ranges … 11037 11041`: 11038 to 11040 whole on every line; on 11041, 29 ranges.

**The record and the direction: theirs acted.** On 11041 group 133 (who=2, `stamp` 11040, `num` 3, list 32, 34, 35)
agrees on everything but `order_num`, 0 in ours and 1 in theirs; its three members, the Bowmen squad `2/32` →
`2/34` → `2/35` (TI 170, `Bowmen`, land, stance 5), each hold one order in theirs and none in ours. The original's
bytes for each order are written at `AttackOrder::walk_data@0047f260`: `ox` 2007, `whom` 0, `uid` 13, the human's
`0/2007`. The `(49, 1)` record gone is who=2's Transport Barge `2/49` (TI 320), gone on both sides: on 11040 it
stands at (15269, 12477) carrying the squad, and on 11041 the squad is ashore at (15144, 12552) on both. The two
figures' parts (`1/166`'s and `2/45`'s `end_time`, `cur_anim`) go with it: neither is read past the build, which
clears them.

| state 11041 | ours (base) | theirs |
|---|---|---|
| groups record 133 `order_num` | 0 | 1 |
| units `2/32`, `2/34`, `2/35`: `orders.count`; the order | 0; none | 1; `ATTACK 0/2007 uid 13` |
| units `2/32` `dest_angle` | −693370880 | −1466236928 |
| units line; groups line | 4219263361; 3474154544 | 21427313; 989160497 |

**The unit, named, and its chain.** A probe (one commit, `78ec49093`, reverted whole) printed ours' barge on
11040: orders `[MoveTo (11016, 11976) flags 1, Attack (2007, 0, 13) flags 0x14 mandatory, group MoveTo flags 1]`,
`combat.target` none. Its landing is `disembark_squad`'s arm (`Object::eject_contents@0064cd20`, `uber_size > 1`):
a stack group of the boat, `Group::set_up_insert@0070e520` (the leader's orders with `flags & 4`, so the attack
alone), the squad added, `push_group` (group 133), and `Group::finish_insert@0070e620`.

**The rule**: `finish_insert`'s case 10 (`0070e620:122`–`:125`) calls `action_attack(this, *(copy + 8), *(copy +
0xc), *(byte *)(copy + 0x1c), QUEUE_LAST, 0)` — the copy's own `ox`, `whom` and mandatory byte (`AttackOrder +0x1c`,
`types.txt`). This crate's view (`SimInsert::action_attack`) read the target off the **leader's** `combat.target`,
written when `AttackOrder` held no target of its own (item 3372); the barge's is none, so ours issued nothing.

**The build**: case 10 resolves the copy's `(ox, whom)` (`object_holding`) and passes its `mandatory`
(`crates/sim/src/groups/group/state.rs`); `Insert` no longer carries the leader's aim. A cleared pair issues
nothing, as `action_attack`'s `whom >= 0` refuses it. Killers: `a_landed_squad_takes_the_boat_s_queued_attack_off_the_copy`
(`crates/sim/src/ai/transport/tests.rs`: a barge holding a move and an action attack and no target lands a squad,
which holds that attack alone, on the copy's triple and mandatory) and
`row_117_s_barge_lands_its_bowmen_on_its_queued_attack_on_run2016` (rondata: run2016's file to 11040, the barge's
attack queued and its target none; on 11041 each Bowman holds that attack alone, units and groups sums theirs').
`tools/mutate.py` with the leader's target restored: held on each (`zsh exited 101`), the killer the only failure.

**The value diff**: on 11041 the units line is theirs' (21427313) and the groups line theirs' (989160497), and
`print_ranges … 11037 11291` on the build reads **0 ranges**. **Row 117 is whole**: 24,001 of 24,001 states on all
twelve lines (`SCORES_THIRTEENTH[5].moved`, `repin_held.py --row 117 --write`): units, groups and guys 11,041, world
11,042, builds 11,115, leaders 11,139, cities 11,151, goods 11,297 and ammo 22,810 → 24,001. The other seven rows
score as pinned. **The thirteenth reads 6 of 8 whole** (`HELD_OUT_THIRTEENTH_LINE` (5, 8) → (6, 8)).

## 25.3 Row 57 from 7362: an Armed Caravan bears its turret from its turret (item 5043)

**The booking**: units and guys part first on 7362 (run2013, sums alone), 152 states after round 12's research;
the solve fit four one-byte changes of +13, two `path[k]` bytes and two `guy` bytes, and two units records gone
against the state before. **The take**: run2029, every line's ranges from 7358 to 7612 (`docs/RUNS.md`).
`print_ranges … 7358 7362`: 7359 to 7361 whole on every line; on 7362, **2 ranges**, one field: the solve's
`guy[42]` fit (record 32), the `path[k]` fits and the gone records were coincidences of the sum.

| state 7362, who=2's `2/32` guy 0 | ours (base) | theirs |
|---|---|---|
| `des_turret_angles[0]` | −1,622,611,712 | −1,621,759,744 (`+13 << 16`) |
| units line; guys line | 3478634836; 1776649089 | 1761460577; 1479312270 |

**The unit, named**: `2/32` is who=2's Armed Caravan (TI 60, TY 10, land), trading (`MoveTo`, then `Trade` home 0
to 12), guy 0 on piece 2122 (`ARMEDCARAVAN-DEFAULT-AGE1`). Its `combat.target` is none; the guy's own aim holds
`1/84`. A probe (four commits from `6607ddde7`, reverted whole) printed ours' `set_all_pivots` on tick 7361: from
(30684, 36854) to (29444, 36352), facing 812,652,288, piece 2122 at `offset_at`'s seam, so the vector (0, 0). **The
direction: ours bore from the wrong point**: `facing` and the figure's angle agree on both sides, so the bearing is
what parts, by a vector of a few units.

**The rule**: `Guy::set_all_pivots@005d8bc0` bears from the unit's point plus node 4's `(4, 0, 0)` entry turned by
the facing (`docs/COMBAT.md` §54). Piece 2122 had no row (parked 5007a): no packet on disk held its
`CHAR_DEFAULT`. **run2031's packet** (row 57 at logger frame 7361; `frame_snapshot.py` verified the frame and its
8 anchors) does: `get_position.py … entries 2122` reads `(4, 0, 0)` as `(−0.04, 0.59, 42.58)` (`0xbd23d70a
0x3f170a27`), `RData +0x88` 1.09 — not the `(−0.04, 0.4818)` its `CHAR_ATTACK1`/`2` frame-12 pivot rows hold, which
was the proxy a fit would have taken. At 812,652,288 the vector is (−2, 1), and the bearing is theirs'.

**The build**: `NODES` row `(2122, 4)` (`crates/sim/src/data/pivot.rs`). Killers:
`row_57_s_armed_caravan_bears_its_turret_from_its_turret` (sim: the tick's geometry, theirs' angle through the row,
ours' without) and `row_57_s_armed_caravan_aims_from_its_turret_on_run2013` (rondata: run2013's file to 7362, the
caravan's `des_turret_angles[0]` and theirs' units and guys sums). `tools/mutate.py` with the row keyed off 2122:
held on each (`zsh exited 101`); in `pivot::` the killer and the census test fail, nothing else.

**The value diff**: on 7362 the units line is theirs' (1761460577) and the guys line theirs' (1479312270);
`print_ranges … 7359 7612` on the build reads nothing on any line before 7536. **Row 57 moves**
(`SCORES_THIRTEENTH[2].moved`, `repin_held.py --row 57 --write`): units and guys 7362 → 7546 (agreeing 7,469 →
7,546). The other seven rows score as pinned. The thirteenth stays 6 of 8 whole.

**The next word: ammo 7536**, record 3, a round whose `launch_x`/`launch_y` (ours 31509, 38291; theirs 31498, 38159)
and `sz` (61; 290) part, every later field with them: a release from the hull where theirs leaves from a muzzle. Not
read here. Piece 2122's `CHAR_ATTACKWALK` key has no `RELEASES` row (parked 5007b), and run2031's packet stores its
anim-10 frame-12 entries, node 4 `(−0.9435, 0.59, 42.71)` and node 0 `(4.2891, −23.9786, 1.1421)`: the shooter is
to be named first.

**What is not established.** Piece 4234 (the caravan's age-2 piece) still has no node; run2031's packet was not
asked for it. Whether record 3's shooter on 7536 is `2/32` is not read.

**What is not established.** `finish_insert`'s other unbuilt cases (gather, board, follow, spell, trade,
attack-ground, garrison) still reach no action here (`SimInsert`'s SEAM). `object_holding` resolves the pair by
owner and number alone, as `action_attack@00712490` takes no uid; a copy whose slot was reused since its order was
written is read at the call, not diffed.

### 25.4 Row 97 from 3919 (item 5044)

The rule: `docs/COMBAT.md` §61.2. The story: `docs/journal/2026-12-04-item-5044.md`.

### 25.5 Row 57 from 7536: the Armed Caravan fires on the march from its turret (item 5056)

**The booking**: ammo parts first on 7536 (§25.3's next word), record 3: launch ours (31509, 38291) against theirs
(31498, 38159), `sz` 61 against 290, `total_time` 12 against 11. The pass's seam walk: `launch_point`'s fallback fires
six rounds on this row, the first on 7536, and on no other walk of 112.

**The rounds, named** (a probe at the fallback, `f183a16ed` and `00582186a`, reverted whole): the first is who=2's
Armed Caravan `2/32` (`TypeIndex` 60, land), guy 0 on piece 2122, `CHAR_ATTACKWALK` (anim 10) at start 12, node 0,
released on tick 7535 from the figure's square (31509, 38291), facing −1,229,783,040. That is the key parked 5007b.
**The direction: ours made the round from the wrong point.** Both sides made it on the same tick, and theirs left
the turret. The seam walk on the build reads none of the six (`held_seams::FALLBACK`'s thirteenth 6 → 0), so all
six took this key.

**The row** (`pivot::RELEASES`, `(2122, CHAR_ATTACKWALK, 12)`, node 0): item 5007's `pivot_measure.py` on run2031's
packet (`init_position` answers the key there; the scripts and cells are under
`~/ron-data/lab-experiments/2026-12-05-item-5056/`). The pivot entry `(4, 10, 12)` is `(−0.9435, 0.59, 42.71)`
(`0xbf71876b 0x3f170a27 0x422ada62`), not the attack frames' `(−0.04, 0.4818)`. The release entry `(0, 10, 12)` is
`(4.2891, −23.9786, 1.1421)`, and `RData +0x88` is 1.09, as for the other rows. `get_position`'s pivot arm was swept
over 361 facings × 256 turret steps: **92,416 of 92,416 cells** agree with `release_offset_at`, two of them float
landings, `(59, 176)` and `(180, 77)`
(`the_original_s_release_agrees_on_every_cell_for_piece_2122_s_walk`, `RON_RELEASE_TABLE_5056`). The turret node
`(4, 0, 0)` agrees with `NODES`' `(2122, 4)` (§25.3). The bays' lister's walk keys go 30 → 29.

**The value diff**, state 7536, the caravan's round (`row_57_s_armed_caravan_fires_on_the_march_from_its_turret_on_run2013`):

| record 3 | ours (base) | theirs | ours now |
|---|---|---|---|
| `launch_x`, `launch_y` | 31509, 38291 | 31498, 38159 | 31498, 38159 |
| `sz` | 61 | 290 | 290 |
| `total_time` | 12 | 11 | 11 |

**Row 57 moves** (`SCORES_THIRTEENTH[2].moved`, `repin_held.py --row 57 --write`): first parting 7536 → **9108**
(units), and every line's with it: ammo 7536 → 10505, units 7546 → 9108, leaders 7546 → 9608, guys 7546 → 10497,
world 7546 → 10499, groups 7546 → 10511, builds 7561 → 10515, cities 7619 → 10574, deaths 7546 → 10579. Goods comes
whole (7907 → none). The other seven rows score as pinned. The thirteenth stays 6 of 8 whole. `tools/mutate.py` with
the row keyed to `CHAR_ATTACK3`: held (`zsh exited 101`), and the leaf reads ours' old (31509, 38291), `sz` 61.

**The next word: units 9108.** run2013 holds sums alone there, and run2029's ranges end at 7612.

**What is not established.** ~~Units 9108 is not read: it needs a solve or a ranges take.~~ Read and built by
item 5064 off run2052's ranges (§25.6): the patriot `2/92`'s re-cast Ambush. Piece 4234's eight walk keys
(the caravan's age-2 piece) and its node are still unrowed. No packet on disk fields it.

### 25.6 Row 57 from 9108: a re-cast Ambush drops its bits on the first cast's end (item 5064)

**The booking**: units parts first on 9108 (§25.5's next word); run2013 holds sums alone there, and the solve fit
one one-byte change and 161 two-byte changes. **The take**: run2052, every line's ranges from 9104 to 9358
(`docs/RUNS.md`). `print_ranges … 9105 9108`: 9105 to 9107 whole on every line. On 9108, **2 ranges**, both on the
units line, both who=2's:

| state 9108 | ours (base) | theirs |
|---|---|---|
| `2/92` (slot 902, TI 354) `unit_masks` | 8661002 (`0x84280a`) | 8650762 (`0x84000a`) |
| `2/92` `mana_burn` | 2000 | 1999 |
| `2/157` (slot 1558, TI 321) `unit_masks` | 8652810 (`0x84080a`) | 8650762 (`0x84000a`) |

**The units, named.** `2/92` is TI 354, `0x162`, a military patriot (land), a hero marching on an `AttackTo`.
`2/157` is TI 321, a land soldier of the same owner. Ours holds `0x2000` (ambushing) and `0x800` (cloak) on the
hero, and `0x800` on the soldier inside its aura (`process_cloak`). Theirs holds neither bit from 9108, and its
`mana_burn` falls one a state (1999, 1998, …, 1986 on 9121), the recovery `recover_mana` gates on `0x2000`.

**The direction: theirs acted.** A probe (`39e16aead` and `ba80620f2`, reverted whole) dated ours' casts. `2/92`
cast Ambush on 8207 (end 9106, burn 1000) and again on 8851, still ambushing (burn 1000 → 2000, end 9750). Ours
overwrote the end. The burn agrees to 9107 on both sides, so theirs paid the second cast too. Theirs then ends the
Ambush on 9108, the first cast's expiry (`end < frame`), 642 frames before ours.

**The rule.** `SpellType::cast_ambush@00671610` **appends** an `ActiveSpell` `{0x27b, frame, frame + extent}` to the
hero's `Array<ActiveSpell>` (`increase_size` when full, then the entry at `count × 0xc`), whatever it holds, and
ors `0x2800` into `unit_masks`. `cast_march@00671500` does the same with `0x27c` and `0x8000`.
`Caster::process_spells@00739ad0` walks the array from its last entry. Each entry whose end has passed is removed,
and its kind's arm clears the bits **unconditionally** (`&= 0xffffd7ff`, `&= 0xffff7fff`). A second Ambush entry
does not keep `0x2000` up past the first's end. After the walk, `verify_spell_flags` runs if either arm did. The close
(`param_3` 1) takes every entry, and its arms clear the bits of each kind the array held.

**The build.** `Unit::active_spells` (`Vec<ActiveSpell>`, `{spell, end}`): `cast_ambush` and `cast_march` append,
and `process_spells` and `close_hero_spells` walk the list. `ambushing` and `marching` stay the bits, each holding
the end of the cast that last set it. Killers:
`a_re_cast_ambush_drops_its_bits_on_the_first_cast_s_end` (sim: two casts 50 frames apart, the bits down on the
first's end, the second entry standing) and
`row_57_s_patriot_drops_its_ambush_on_the_first_cast_s_end_on_run2052` (rondata: row 57's file to 9108, `2/92`
theirs' 1999 with the bits down, `2/157` uncloaked, one entry left, ending 9750). `tools/mutate.py` with a re-cast
clearing the list first (ours' old overwrite): held (`zsh exited 101`), both killers red. The item-4400 test's second
hero, whose bit was set by hand, takes the entry its cast would have made.

**The value diff**: on 9108 `2/92`'s `unit_masks` is theirs' 8650762 and its `mana_burn` 1999, and `2/157`'s is
8650762. On the build, `print_ranges … 9105 9358` reads 0 ranges on every line. **Row 57 moves**
(`SCORES_THIRTEENTH[2].moved`, `repin_held.py --row 57 --write`): first parting 9108 → **10497** (units and
guys), units agreeing 9,108 → 10,497, leaders 9608 → 10501 (agreeing 10,364 → 10,508). The other seven rows score
as pinned. The thirteenth stays 6 of 8 whole.

**The next word: units and guys 10497**, run2013 sums alone; run2052's ranges end at 9358.

**What is not established.** The Forced March half (`0x27c`) is built from the same reading, and no diff backs it:
no walk was found re-casting a march inside a march. Bribe's mask copy (`spells/bribe.rs`) carries `marching` and
no list. A bribed hero, if one can be bribed, keeps its bit with no entry to expire it, as the original's copy of
`unit_masks` would, but that is not read. `0x283`'s shockwave entry is not cast here.

### 25.7 Row 57 from 10497: a Spy's Bribe on a figure its barge took is handed back (item 5068)

**The booking**: units and guys part first on 10497 (§25.6's next word). Item 5067's first act, on run2056's ranges
(10493 to 10747), found **12 ranges, all on who=2's Spy `2/203`** (slot 1236, TI 58, the Spy, land):

| state 10497, `2/203` | ours (base) | theirs |
|---|---|---|
| `orders.count`, head `order.type` | 2, 14 (Bribe `0x275` on `1/192`) | 1, 2 (its move to (24792, 23016)) |
| `mana_burn`, `spell_time` | 1000, 1 | 0, 0 |
| `unit_masks` | 8781834 (`0x86000a`) | 8650762 (`0x84000a`) |
| `visible`, `cavarch_o`/`uid` | 2, 192/568 | 0, 45/670 |
| guy `cur_anim`, `angle` | 13, −509214720 | 0, −539361280 |

**The units, named.** `1/192` is TI 135, a land soldier, the middle figure of the squad `1/187 → 1/192 → 1/201`. On
10497 it and its captain are inside `1/180`, a new boat of type 321, on both sides. **The direction: ours acted**
(5067): the cast order is ours alone, paid.

**The term** (run2058's packet at logger frame 10496; the reading step by step is in `docs/RUNS.md` and the journal).
Theirs orders the Bribe too (`think_spellcaster` returns 1 on `2/203`), and pays it in the walk (`mana_burn` 1000).
Its re-read then finds `1/192` off the map, and `get_inside` hands it the barge `0xb4`. `is_valid_target(2, 180, 1)`
answers 0. `kill_current_order`'s `unpay_cast_costs` writes the burn back to 0. 5067's "theirs pays first, so 0 means
never reached" missed the refund.

**The rule.** `Unit::do_cast@005ebfe0`'s targeted half, after the payment and the captain arm (`5ec151`..`5ec182`,
item 4765), asks the target's vslot `+0xbc`. A building's slot is `0041e0e0`, a constant 1, so only a unit is ever
re-read. A unit off the map is replaced by `get_inside`'s answer. That answer is the climb up `inside_up` while the
container is a unit (vslot `+0x18`), ending on the first container that is not a unit or whose `inside_up` is
negative. The container is written into the order with its `uid`. A negative answer kills (`5ec1a0`..`5ec21b`).
`is_valid_target` is then asked of the container, so a craft that takes it is cast on the container.

**The build.** `Sim::get_inside` (`crates/sim/src/spells/cast.rs`): a building garrison answers its building. A
rider climbs `inside_unit` to the top, or to the first building. `do_cast_targeted` takes the arm between the
captain hand-over and `spell_valid_target`. The SEAM "the captain and inside re-reads of the target" is closed.
Ours' `kill_current_order` already refunds a paid cast (item 1302). Killers:
`a_target_inside_a_boat_hands_the_cast_to_the_boat` (sim: a Sniper on a rider two boats deep is cast on the outer
one; that boat refused, the order dies and the 1000 comes back) and
`row_57_s_spy_s_bribe_on_a_boarded_figure_is_handed_back_on_run2056` (rondata: row 57's file to 10497, `2/203` holds
its one move with burn 0 and clock 0, `1/192` inside `1/180`). `tools/mutate.py` with the arm switched off (`&& false`): held (`zsh exited 101`) on each killer, run apart.

**The value diff**: on 10497 `2/203`'s `orders.count` is theirs' 1 with the move at the head, `mana_burn` 0,
`spell_time` 0, `unit_masks` 8650762, `visible` 0 and guy `cur_anim` 0. On the build, `print_ranges … run2056/map-18
10494 10747` reads **0 ranges** on every line. **Row 57 moves** (`SCORES_THIRTEENTH[2].moved`, `repin_held.py --row
57 --write`): **eleven lines whole for all 24,001 states**. The row's first parting moves 10497 → **13053** (groups,
agreeing 10,516 → 23,750; the old `groups` first, 10511, was downstream of the Spy). Units, builds, ammo, deaths, guys,
leaders, cities and world are whole. The other seven rows score as pinned. The thirteenth stays 6 of 8 whole, and row
57 is one line from whole.

**The next word: groups 13053**, row 57. run2013 holds sums alone there, and no ranges on disk reach it.

**What is not established.** No capture shows a cast the container *takes* (a craft valid on a boat, or a unit
garrisoned in a building, retargeted to the building). That half is built from the reading, and only the sim test
reaches it. The climb through a building with a unit inside it, and a boat inside a building, are read and not run.

## 25.8 Row 97 from 16552: a unit healed past its hits weighs its hits (item 5078)

**The booking**: run2076's ranges (the pass's take, 16548 to 16802) agree on 16549 to 16551; on 16552 the building
`0/2011` holds `attack_ox` 225 in ours and 223 in theirs, its round (ammo record 3) flies at the same, and `1/225`
and `1/223` swap `targeted`. On 16549 to 16551 both sides hold `attack_ox` 224; on 16552 its `recharging` runs out
and it searches again.

**The units, named** (`RON_DEBUG_UNIT` through a probe walk, `42fde837c`, reverted whole as `37426bb8c`): `1/223`
(slot 632), `1/224` (633) and `1/225` (634) are Infantry, `TY` 52, `TI` 102, land, army 3, standing on a guard. Each
is healed past its hits: `myhits` 161, `damage` −7, −11 and −3 (health 168, 172 and 164). **Theirs' pick stands on
the same frame as ours'** (the search on tick 16551), so the term is the search's.

**Ours' search** (the same probe, each candidate in `find_nearby_target_as` for `0/2011`): eleven candidates, every
one out of range, `targeted` 0. `1/223` at dist 2232 weighs 169,429 and scores 14,119; `1/225` at 2184 weighs 171,561
and scores 14,296; both in the bucket `/ 12`. The held `1/224` takes the current-target arm's `/ 2` (10,391).

**The reading.** `compare_target@0064e5c0` divides by the target's hits left (`64ea06`..), and inlines
`ObjectData::hits_left@006535c0` when the vslot is that function (it is, at `+0x114`, on all fifteen object
vtables): the type's hits (`+0x11c`(0), `UnitData::hits@00610890`, `+0x20`, the dump's `myhits`) less `damage`
(`+0x24`), 0 when either is negative, **and capped at the hits**. Ours read the health, `myhits − damage`, floored at
0 and never capped, so a negative `damage` weighed more health than the unit has. Both units weigh 161 in theirs.

**The build.** `Sim::hits_left` caps a unit's at its `max_health` (the dump's `myhits`, checksum-backed) and answers 0
when either is negative. On the build `1/223` and `1/225` both weigh 173,229 and score 14,435; the scan meets
`1/223` first and keeps the tie (`find_nearby_target`'s `>`), as theirs does.

- Killer: `combat::fight::tests::a_unit_healed_past_its_hits_weighs_its_hits` (a building weighs one unit at health
  160, 164 and 168 of 161; the last two must agree).
- Mutation: `tools/mutate.py --edit crates/sim/src/combat/fight/stats.rs 'left.min(hits)' 'left'` over
  `combat::fight::tests::`: `mutation: held — zsh exited 101`, the killer alone of 180 failing.
- `print_ranges … run2076/map-14 16549 16802` on the build: **0 ranges differ on states 16549..=16802**.

**The value diff**, state 16552:

| record | field | ours (base) | theirs | ours now |
|---|---|---|---|---|
| builds 2011 (`0/2011`) | `attack_ox` | 225 | 223 | 223 |
| ammo 3 | `ox` | 225 | 223 | 223 |
| ammo 3 | `land_x`, `land_y` | 40196, 38663 | 40292, 38615 | 40292, 38615 |
| units 223 (`1/223`, slot 632) | `targeted` | 0 | 1 | 1 |
| units 225 (`1/225`, slot 634) | `targeted` | 1 | 0 | 0 |

**Row 97 moves** (`SCORES_THIRTEENTH[4].moved`, `repin_held.py --row 97 --write`): first parting 16552 → **20788**
(world, agreeing 16,708 → 20,788); units, builds, guys and leaders 16552..16698 → 23580, ammo → 23581, cities → 23598,
groups → 23607, deaths → 23609. Goods comes whole (first 20746 → none), beside items and walls. The other
seven rows score as pinned, and every other battery as pinned (`held_out_games_score_as_pinned`, fifteen tests,
1,239 s). The thirteenth stays 7 of 8 whole.

~~**The next word: world 20788**, row 97. run2015 holds sums alone there, and run2076's ranges end at 16802.~~
Taken by item 5081: §25.9.

**What is not established.**
- A building's hits left keeps its health, floored at 0 and uncapped: `BuildData::hits@0062e740` reads `+0x54`
  (`construct_hits`) with a queue arm (types `0x29a`, `0x286`) this crate does not carry, and `do_attack`'s inline
  copy for a `Build` (`622983`..`6229be`) is the same cap. No diff has shown a building healed past its hits.
  A `SEAM` in `Sim::hits_left` says so.
- `ObjectData::hits_left`'s other callers in the original are not listed here; ours has two readers
  (`compare_target` and the shot's zero test in `projectiles.rs`), and the cap moves only the first.

## 25.9 Row 97 from 20788: a defeat's hand-over remasks the new half (item 5081)

**The booking**: world parts first on 20788, every other line agreeing (ours 724919251, theirs 3254281138). The
solve on run2015's sums fitted no single byte. **The take**: run2081, row 97's file from 20784 to 21038 with every
line's ranges (`docs/RUNS.md`).

**Printed** (`print_ranges … run2081/map-14 20785 20789`): 20785 to 20787 agree. On 20788 four world ranges part:
cells 2644, 2703 and 2766 at byte 18, `WData.bad` (8|7, 14|15, 8|7), and the tile masks at bytes 85953, 86431 and
88375, bit `0x2000` (`tile::BAD_PATH`) of tiles (16, 179), (15, 180) and (27, 184). Those are the three cells' tiles.
Ours sets the bit on (16, 179) and (27, 184) and clears it on (15, 180); theirs does the opposite. `BLOCKED` agrees on
every tile.

**The event** (a probe walk, `c79178a29`, reverted whole as `39fa25e44`): on 20788 who 2 falls (`Sim::defeat` →
`defeat_captor_arm`). Its five cities go to who 1 by `capture_city`, which remasks every swapped building through
`remask_swapped`, among them the Oil Well `1/2085` (corner (12, 180), 4×4, template `1001 0110 0110 1001`). That
remask clears (15, 180) and sets (16, 179) in ours. Then the walk hands over who 2's buildings outside any city:
the AutoPlant `1/266` (corner (13, 176), 4×4, all blocking), the Factory `1/274` ((24, 181), 4×4) and the Airbase
`1/271` ((28, 176), 5×9). Ours swapped each, closed the old half silently (reason 5) and masked nothing.

**The reading.** `Leader::defeat_by@006d1c80:186`–`:200`, the listing at `6d20b6`..`6d213b`: `swap_team` (`+0x94`),
the new half's `activate` (`+0x1a8`, `(0, 1, 0)`), the old half's `close` (`+0x150`, **`(0, −1, 0)`**, reason 0),
then **`Wall::mask_me(new, 1, 1)`**, the push `capture_city`'s own remask makes (`735016`). `Wall::close@0063f6e0:86`
unmasks a started building on every reason but 5, so the old footprint is unmasked before the new one is masked.
`BuildType::mask_me@006312a0` walks the footprint column by column, and `World::set_blocked_at@006b4900` on a tile it
blocks clears that tile's `BAD_PATH` and sets its eight neighbours'. So the AutoPlant's last tile (16, 179) and the
Factory's last tile (27, 184) end without the bit. (15, 180), a neighbour of the AutoPlant's blocked column, gets
its bit back after the Oil Well's remask cleared it.

**The build.** `defeat_captor_arm`'s swap arm calls `close_building_for(b, 0)` (the cell's `CLOSED` flag, and the
unmask that reason 5 skips) and then `remask_swapped(vec![n])`. The explicit `mark_closed_cell` is gone, because
the reason-0 close sets it. `print_ranges … run2081/map-14 20785 21038` on the build: **0 ranges differ on states
20785..=21038**.

- Killer: `cities_tests::a_defeat_s_hand_over_remasks_the_new_half` (a Granary handed over by `defeat`, its last
  tile's `BAD_PATH` put back on before the fall: the remask clears it, and the cell's `bad` with it).
- Mutation: `tools/mutate.py --edit crates/sim/src/cities/capture.rs` dropping `self.remask_swapped(vec![n]);`,
  over `cities_tests::`: `mutation: held — zsh exited 101`, the killer alone of 305 failing.

**The value diff**, state 20788 (world line, the original's coordinates):

| range | field | ours (base) | theirs | ours now |
|---|---|---|---|---|
| cell 2644 (4, 44) | `bad` | 8 | 7 | 7 |
| cell 2703 (3, 45) | `bad` | 14 | 15 | 15 |
| cell 2766 (6, 46) | `bad` | 8 | 7 | 7 |
| mask, tile (16, 179) | high byte | `0x61` | `0x41` | `0x41` |
| mask, tile (15, 180) | high byte | `0x41` | `0x61` | `0x61` |
| mask, tile (27, 184) | high byte | `0x61` | `0x41` | `0x41` |

**Row 97 moves** (`SCORES_THIRTEENTH[4].moved`, `repin_held.py --row 97 --write`): world first 20788 → **23580**
(agreeing 20,788 → 23,580), so the row's first parting goes 20788 → 23580: builds, guys, leaders, units and world
together. Every other row and battery scores as pinned (`held_out_games_score_as_pinned`, fifteen tests).

~~**The next word: 23580**, row 97, five lines on one state. run2015 holds sums alone there, and run2081's ranges end
at 21038.~~ Answered by item 5085 (§25.10): a building's blow on a site, quadrupled twice in ours.

**What is not established.**
- The reason-0 close also differs from reason 5 in ours' `clean_queue(b, !silent)`: reason 0 refunds. The original's
  refund reads the game's semaphore (`Build::close@00628980`, `clean_queue(this, ~(sem[1] >> 3) & 1)`), not the
  reason. `Leader::defeat` has already emptied the loser's queues (item 4875), so here nothing is refunded either
  way. A capture's reason-5 close that still holds a queue would part on it.
- `Wall::close@0063f6e0:65` calls `Doober::add_cover_doober` for a started building on any reason but 5, so the
  old half now takes one in theirs. No crate code carries cover doobers (`grep cover_doober`), and no line has parted
  on one. Reason 0 skips `refresh_nearby_tiles` (`:156`), and ours already does.

## 25.10 Row 97 from 23580: a building's blow on a site is quadrupled once (item 5085)

**The booking**: builds, guys, leaders, units and world part together on 23580 (run2015's sums alone). The solve read
"record 2128 gone in theirs". **The take**: run2088, row 97's file from 23576 to 24000 with every line's ranges
(`docs/RUNS.md`). The booking's 24001 is past what the runner takes, and 24000 is the file's length.

**Printed** (`print_ranges … run2088/map-14 23577 23581`): 23577 to 23579 agree. On 23579 both sides hold builds
record 2128, who=1's site of TI 446 at (6048, 20640): `frame_started` 23561, `construct_hits` 168, `damage` 0, city 7.
On 23580 **ours' builds line lacks it and theirs' keeps it** (6,074 ranges against 6,112, 38 in the original alone),
so the booking's direction was the other way: the record is gone in ours. Theirs' record carries `damage` 70.
Record 2130's `city_down` reads 2128 in theirs and −1 in ours, unit 39 (who 1, TI 50) is wounded in theirs, and on
23581 it targets `1/2128` in theirs and `1/2080` in ours. The world's four cells under the footprint, the leaders'
counts and nine buildings' `build_masks` `0x100` follow from the one close.

**The event** (a probe walk, `e38f22fc1` and `e65f78ddd`, reverted whole as `a00b2cb4b`): on the tick 23580 records,
a round lands and closes ours' site with reason 1: `land` → `do_damage_round` → `damage_building` →
`close_building_for`. The blow is a building's (`by` a building, ours' slot 117), and `damage_building` took it as
**280 whole** against `construct_hits` 177: `Died`, 103 over.

**The reading.** `ObjectData::get_damage@00644130` quadruples a blow (`iVar8 << 2`) when the attacker's vslot `0x20`
and the target's both answer 1 (a `Build`, not a `Wall` or a unit: `Buffer::is_pending_load` on `Build`,
`Window::get_button` on the rest, `vtables.txt`) and the target's `flags & 4` is clear. `docs/COMBAT.md` §6 step 6
carries it, and `combat::damage` built it (item 3356). `Object::take_damage@00652020` multiplies nothing: its blow
is `param_1` plus the carry (`0065230b`). Ours' `damage_building` quadrupled the same blow a second time, a rule from
the crate's first cities commit, written before `get_damage` was a port. So ours' 70 became 280, where theirs took 70.

**The build.** `damage_building`'s ×4 is gone. `print_ranges … run2088/map-14 23577 24000` on the build: **0 ranges
differ on states 23577..=24000**.

- Killer: `cities_tests::a_building_s_blow_on_a_site_is_taken_as_it_comes` (a building's 70 on a site of 177: `damage`
  70, health 107, the site standing, its `job_counter` 3,500 lower).
- Mutation: `tools/mutate.py --edit crates/sim/src/combat/fight/delivery.rs`, putting back the ×4 for a site struck by
  a building, over `cities_tests::`: `mutation: held — zsh exited 101`, the killer alone of 306 failing.

**The value diff**, state 23580 (builds line, the original's coordinates):

| record | field | ours (base) | theirs | ours now |
|---|---|---|---|---|
| 2128 (who 1, TI 446) | in the line | closed | open | open |
| 2128 | `damage` | 280, closed | 70 | 70 |
| 2130 | `city_down` | −1 | 2128 | 2128 |
| units 39 (who 1, TI 50) | `damage`, `damage_frac` | 0, 0 | 2, 4 | 2, 4 |

**Row 97 is whole** (`SCORES_THIRTEENTH[4].moved`, `repin_held.py --row 97 --write`): every line agrees on 24,001 of
24,001 states (units, builds, guys, leaders and world from 23,580; ammo 23,581, cities 23,598, groups 23,607, deaths
23,609), so the row's first parting goes 23580 → none. The other rows score as pinned.

**What is not established.**
- The attacker is named by ours' slot alone (`Building(117)`); its owner and type were not printed.
- Every path ours sends to `damage_building` with a building as `by` comes through `get_damage` (the landing and the
  direct blow). A building blow that skipped `get_damage` would now take no ×4 where the original's caller might
  apply one. None is known.

## 26. Parity held out, fourteenth: rows 14 to 154, declared as the thirteenth (item 5047)

**The rule** (DECISIONS 166 §4, 169 §4, 172 §2): rows 14, 34, …, 154 of the order `Start:` counts, residue 14,
which no battery has used (the taken residues are 0, 1, 3, 5, 6, 8, 10, 11, 13, 15, 16, 17 and 18), with the
thirteenth's seats, team, length and human (§25): each file closes on 24,000 (`FOURTEENTH_FRAMES`), thirty-nine
rounds to 23,400, the nineteen kinds twice, and each round on `600 r +` 6, 8 and 10 a building placed, a unit queued
and a technology researched (`building_rule`, `building_orders`), read off each row's built start. Nothing in the
rule changes; only the rows.

**Why residue 14.** Item 5031's survey (§25) left three untaken residues with four rows that start in age 0 and run
every age: 4, 14 and 19 (2 is refused; 7 and 9 hold three, 12 two). Such rows played the length in the twelfth and
thirteenth, and the low difficulties among them most surely. **Residue 19 was printed first and refused**: row 119
(Southwest Mesa) has no clear Farm site near the capital, so `building_rule` names no human, and row 159's slot 1 is
already tribe 0, the nation its seat (`k` = 7) adds. Of the other two, residue 14's every-age rows sit at
`DIFFICULTY` 0, 2, 1 and 3 and residue 4's at 3, 0, 5 and 2, so 14 was taken. Neither reaches a start the building
human was never given: 14's held rows start in ages 2, 1, 5 and 7, which the twelfth's rows 71, 91 (2), 31 (5) and
111 (7) and the thirteenth's row 37 (1) already gave. All four held rows sit at `DIFFICULTY` 5, where the twelfth and
thirteenth closed early most; that is a count over twenty-four games, not a reading of why the original closes one.

**The seats.** The thirteenth's, which are the tenth's: tribes 20, 21, 22, 23, 11, 17, 17 and 0; on rows 14, 54, 94
and 134 the human and the added computer are team 0, and on rows 34, 74, 114 and 154 the two computers are team 1.
Every row's lobby holds two seats, and no added nation is already seated on its row (row 34's slot 1 is tribe 23
and its seat adds 21; row 74's is 20 and its seat adds 23).

| row | first capture | `MAP_STYLE` | `DIFFICULTY` | ages | unit `0` | crew | builds | trains | researches |
|---|---|---|---|---|---|---|---|---|---|
| 14 | run1117 | 6 | 0 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 34 | run1180 | 18 | 5 | 2..2 | Explorer, TI 71 | 12 | 39 | 39 | 28 |
| 54 | run1261 | 7 | 5 | 1..1 | Scout, TI 69 | 12 | 39 | 39 | 28 |
| 74 | run1337 | 7 | 5 | 5..5 | Commando, TI 73 | 12 | 39 | 39 | 28 |
| 94 | run1398 | 14 | 5 | 7..7 | Elite Special Forces, TI 77 | 12 | 39 | 39 | 32 |
| 114 | run1525 | 10 | 2 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 134 | run887 | 14 | 1 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 154 | run986 | 18 | 3 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |

The crew are Citizens (TI 50); the camp is `0/2001` (building type 4) on every row; slot 1's unit `0` is slot 0's
type on every row. Every row places and trains on all thirty-nine rounds, and researches on all thirty-nine when it
runs every age, on 28 held to ages 1, 2 and 5, and on 32 held to age 7.

**The declaration is item 5047's first commit**: `HELD_OUT_FOURTEENTH_ROWS`, `HELD_OUT_FOURTEENTH_SEATS`,
`HELD_OUT_FOURTEENTH` and `HELD_OUT_FOURTEENTH_HUMANS`, held by
`the_fourteenth_held_out_eight_are_the_rows_the_rule_names_seated_and_building` (`RON_HELD_OUT_PRINT=14` prints both
tables); the orders by `the_fourteenth_s_orders_are_the_tenth_s_and_a_build_a_train_and_a_research_a_round`, the
eleventh's body. The battery `FOURTEENTH` is `run2033 + k`, off `SPENT`, on `BATTERIES`, with its seam walk
(`held_seams.rs`) and an empty `FALLBACK` row; `tools/repin_held.py` takes residue 14 (`SCORES_FOURTEENTH`).
`ORDINALS` already names the fourteenth and no fifteenth. No `item5047-*` file existed before it. Its rows are taken
sums alone, one game at a time, each waited on, and all eight pinned as found before a leaf is built off one
(DECISIONS 170 §4).

**As found** (item 5047; `SCORES_FOURTEENTH`, each row its run's `docs/RUNS.md` section). As in §25, the frame a row
first parts on, and the round it sits beside, is a booking's frame, not a reading: no row is read until all eight
are pinned and minted (170 §4). A round `r`'s research is on `600 r + 10`.

| row | run | start age | the original's last frame | lines whole | first parting |
|---|---|---|---|---|---|
| 14 | run2033 | 0 | 24000 | 11 | units 7756, 546 states after round 12's research; the line disagrees on 31 states of 24,001 |
| 34 | run2034 | 2 (held) | 4207, ended early | 10 | units and guys 3444, 434 states after round 5's research, apart to the close |
| 54 | run2035 | 1 (held) | 24000 | 1 (walls) | units 13583, 373 states after round 22's research; guys and world 13584, builds 13589, leaders and cities 13601, groups 13663, ammo 14045, deaths 14851, items 15861, goods 22714 |
| 74 | run2036 | 5 (held) | 4270, ended early | 12 | **whole, 4,271 of 4,271** |
| 94 | run2037 | 7 (held) | 17052, ended early | 1 (walls) | ammo 4500, 290 states after round 7's research; units, builds, groups, guys, leaders and cities 4503, world 4504, deaths 4654, items 4866, goods 5183; ours holds `game_over` from 15314 |
| 114 | run2038 | 0 | 24000 | 12 | **whole, 24,001 of 24,001** |
| 134 | run2039 | 0 | 24000 | 12 | **whole, 24,001 of 24,001** |
| 154 | run2040 | 0 | 11471, ended early | 12 | **whole, 11,472 of 11,472** |

**Four of eight whole** as found (`HELD_OUT_FOURTEENTH_LINE` (4, 8)): rows 74, 114, 134 and 154; lines 71 of 96.
**Three of the eight end before 24,000, by the original's own close**, against two of the thirteenth's: rows 34 and
74, both held to one age at `DIFFICULTY` 5, close near 4,200 as the thirteenth's 37 and 77 did; row 94, held to age
7, closes on 17052; and row 154, an every-age row at `DIFFICULTY` 3, closes on 11471, the first every-age row since
the twelfth's 151 to close early. The weighing held for three of the four every-age rows, and two held rows play the
length (54) or most of it (94). The battery compares 133,008 states against the thirteenth's 154,252. Whether our
walk ends the game on the original's frame is still not compared on the early rows (parked 5019a); on row 94 ours
holds `game_over` from 15314, 1,738 states before the original's close and 10,814 after the row's first parting.
`AS_FOUND_BY_START_AGE` [(12, 25), (6, 23)] → [(15, 29), (7, 27)].

### 26.1 Row 34 from 3444: the Mahout bears from its howdah (item 5057)

**Whole: twelve of twelve lines, 4,208 of 4,208 states**, to the original's own close on 4207. The fourteenth reads
5 of 8 whole (`HELD_OUT_FOURTEENTH_LINE` (4, 8) → (5, 8)). This is its first leaf, so it joins `SPENT` (DECISIONS
170 §3, the first-leaf rule; the battery is not whole).

**The unit is who=2's `2/45`, slot 247.** The pass's print (run2041, §26's row 34) names the record by slot, and
`unit_by_o(2, 247)` finds nothing. `RON_DEBUG_UNIT=2/**@3443-3443` names it by its point: a **Mahout**, `TY` 212,
`TI` 262, land, army 0, three guys, guy 0 on **piece 212**. On 3443 it stands at (12747, 10992), facing
−1,023,016,960, under a move to (11256, 10872), with an attack order and a guard behind it. Its turret bears for the first
time on tick 3443, on (11256, 10680).

**The value diff** (units record 45, guy 0; `turret_angles[0]` = `des_turret_angles[0]`):

| state 3444 | ours before | theirs (run2041) | ours now |
|---|---|---|---|
| `turret_angles[0]` | 86,179,840 | 99,418,112 | 99,418,112 |
| `des_turret_angles[0]` | 86,179,840 | 99,418,112 | 99,418,112 |

**The direction: both sides aimed, and ours aimed from the wrong point.** `pivot::NODES` had no row for piece 212,
so `offset_at` answered `(0, 0)` at its seam and ours bore from the unit's point. This is the same defect §20.2
fixed for the Gun Mahout's piece 213. The seam walk's 1,734 entries on this row from 3444 are this figure.

**The row** (no capture; run2049 not taken): run1007b's packet (logger frame 15915, the Indian Great Sahara game)
already held piece 212. Item 3555 had read the piece's node-1 bays off it. `get_position.py … entries 212` reads
eleven rows, `RData +0x88` 1.0, and `(4, 0, 0)` `(5.76, −0.94, 62.36)` (`0x40b851eb 0xbf70a3d8 0x427970a4`). That is
piece 213's point bit for bit. Built as `NODES`' `(212, 4)`. `print_ranges … 3440 4207` then reads 0 ranges.

**Tests.** `pivot::tests::row_34_s_mahout_bears_its_turret_from_its_howdah` (sim: the bearing on the tick's own
inputs, both values) and `held_out::tests::row_34_s_mahout_aims_from_its_howdah_on_run2041` (rondata: the turret on
3444, and every units and guys range on 3444 against run2041's, byte for byte). With the row keyed to 211,
`tools/mutate.py` turns both red. The first test fails at its node, and the second at its turret with the as-found
86,179,840. `artdata::tests::the_turreted_pieces_with_no_node_are_counted` pins the census below.

**The census.** For every type with a `<RESTRICTION>` row, the test walks each guy-0 piece the install holds (each
age, style and gender `Sim::unit_gpiece` walks) and checks it against `NODES` at every restricted node. That gives
127 (piece, node) pairs, 12 of them with no row, on ten pieces:
- the Armed Caravan's age-2 piece 4234 (parked 5043a);
- the Arab Carabineer 492;
- the NA Armored Scout Car 1576, and the Patrol Jeep's 1737, read as 1576;
- the Rocket Artillery's three sets past piece 223: 575, 6559 and 6911;
- Darius 313;
- the Patrol Boat 339, on nodes 4, 5 and 6;
- the Humvee 340.

Before this row there were 13. No open row's walk is known to enter one of the twelve.

**What is not established.** The integer form's float lands for piece 212's node are not swept, as for 213 (§20.2).
The census reads guy 0 only, the ages `0..3` and the styles `0..6` that the piece arithmetic spans, and the pieces the
install's piece table holds. A piece the art binds some other way (a gaia arm, a merchant's stall) is not in it.

### 26.2 Row 14 from 7756: a defensive attack's post is asked of the action and the head (item 5060)

**The unit is who=1's `1/30`, slot 123.** `RON_DEBUG_UNIT=1/**@7755-7756` names it: **Longbowmen**, `TY` 127,
`TI` 177, land, army 1, `DEFENSIVE`. On 7755 it stands at (24359, 32344) under an `ATTACK_TO` to (24168, 31416)
(`flags` 5, the action bit set), with an `ATTACK` on `0/0` (uid 6) queued behind it, posted at (24408, 32616). On
7756 it adds an `ATTACK` on the same target in front (`QUEUE_FIRST`, `add_attack_order`, defensive, not an action).

**The value diff** (units record 30, the current order's `order.attack`):

| state 7756 | ours before | theirs (run2044) | ours now |
|---|---|---|---|
| `def_x` | 24408 | 24360 | 24360 |
| `def_y` | 32616 | 32328 | 32328 |

**The direction: both sides added the attack, and ours took the post from the wrong order.** Theirs' post is the
unit's own `0x30` cell centre: `div_3_table[x >> 4] × 0x30 + 0x18` on (24359, 32332) is (24360, 32328), the
fallback of `UnitData::find_def_pos@00608560`, which `add_attack_order` asks for a defensive order. The function
asks **two orders**, never the list: `get_action@00608450`'s order (the first that is not a transit move) when its
type (vslot `+0x10`) is 10 and its `+0x1d` is set, then the list's **head** when it is a move (vslot `+0x14`) with
`flags & 8`. Here the action is the `ATTACK_TO` and the head carries no `POST`, so neither answers. Ours'
`def_post` scanned every order and returned the first defensive attack's post anywhere in the list: the queued one.
Built as `def_post`'s two arms (`crates/sim/src/orders/attack.rs`); `find_new_target`'s defensive-post arm reads the
same function and follows.

**Tests.** `orders::chase_tests::a_new_attack_posts_on_its_own_cell_past_a_queued_one` (sim: the two posts on the
claim's own shape) and `held_out::tests::row_14_s_longbowman_posts_its_attack_on_its_own_cell_on_run2044` (rondata:
both attacks' posts on 7756, and every units and guys range on 7756 against run2044's, byte for byte).

**What is not established.** A defensive action attack whose `def` this crate holds as `None` returns nothing from
ours' first arm and falls to the head; the original returns its `+0x14/+0x18` as they stand. No order this crate
builds is defensive without a post. `action_of` does not skip type `0x12`, which `get_action`'s loop does.

### 26.3 Row 54 from 13583: a builder done with nothing to gather mends the camp (item 5058)

**The units are who 0's `0/25` and `0/26`, slots 883 and 929**: Citizens (`type` 50, the Citizen's `TypeIndex`),
land, stance 1, the file's human's. `print_ranges … 13580 13583 --rec units:25` holds each under one `BUILD_AT` (type 6)
on `0/2018` (uid 44) through 13582, both sides alike. On 13583 the site is done, and the order is gone on both sides.

**The value diff** (units records 25 and 26 on 13583, run2045):

| state 13583 | ours before | theirs (run2045) | ours now |
|---|---|---|---|
| `0/25` `orders.count` | 0 | 2 | 2 |
| `0/25` orders | none | `MOVE_TO` (35496, 33528), then `REPAIR` (13) on `0/2001` | the same |
| `0/25` `orders_x`, `orders_y` | (34920, 35400), its own place | (35496, 33528) | (35496, 33528) |
| `0/26` `orders.count` | 0 | 2 | 2 |
| `0/26` orders | none | `MOVE_TO` (35496, 33528), then `REPAIR` (13) on `0/2001` | the same |
| `0/26` `orders_x`, `orders_y` | (35202, 35406), its own place | (35496, 33528) | (35496, 33528) |

**The direction: theirs acted, and no package did.** 13583 is no round's frame. The booking guessed a human's order,
but the file carries no package on that turn. The two Citizens were the round's builders. `Unit::do_build@005eebf0`,
on `Wall::do_construct`'s completion with no order left, calls `Unit::build_done@00603bf0`. Its human arm runs
`stance ∈ {1, 2} and find_build_spot()`, then `stance ∈ {0, 1} and find_gather_spot()`. If the gather search comes
back empty, or the stance skips it, the arm goes on to `LAB_00603cf5`: `stance ∈ {1, 2} and find_repair_spot()`,
and only then the finished site's gather tail (`docs/ORDERS.md` §5.5 states all four steps). Ours' human arm went
from the gather search straight to the tail. `find_repair_spot` was already built and tested (item 3187, and the
human arm of `think_peasant`, item 4859). The camp `0/2001` is damaged and in reach, so both Citizens walk to it
and mend it. Built as that step in ours' `build_done` (`crates/sim/src/orders/jobs.rs`).

**Tests.** `orders::all_gathering_tests::a_human_builder_done_with_nothing_to_gather_repairs` (sim: stances 0 and 3
do not repair, and stance 1 repairs) and `held_out::tests::row_54_s_builders_mend_the_camp_when_their_site_is_done_on_run2045`
(rondata: both Citizens' orders on 13583, and every units and guys range on 13583 against run2045's, byte for byte).
Taking the step out turns both red (`tools/mutate.py`, `mutation: held`).

**What is not established.** `build_done`'s select-list call (`select_list` `+0x10`, on the gather arm) is a client
effect and is not modelled. The original reads the stance through vslot `0xf8`. Ours reads `stance` as other readers
of that slot do, and this row does not tell the slot's other overrides apart.

## 26.4 Row 94 from 4500: a guided round chases a plane into its base (item 5059)

**The round is who 2's `2/119`'s, in pool slot 1, guided at who 1's Strategic Bomber `1/94`** (`TypeIndex` 305,
`STRATEGICBOMBER`, air), with a spline (`has_path` 1, `traj` 2). `print_ranges … 4496 4501 --rec ammo:1` holds the
round alike on both sides through 4499: launched from (14869, 9910, 1797), re-planned on 4496 to (15643, 9460, 192)
with seven points. On 4498 the bomber leaves the map at (15644, 9421) and lands in its base: its slot stays live
(`flags & 1`), and `is_on_map` reads 0.

**The value diff** (ammo record 1 on 4500, run2043):

| state 4500 | ours before | theirs (run2043) | ours now |
|---|---|---|---|
| `land_x`, `land_y` | (15643, 9460) | (15644, 9421) | (15644, 9421) |
| `ez` | 192 | 177 | 177 |
| `cur_time`, `total_time` | 4, 7 | 0, 3 | 0, 3 |
| `control_verts[0]` | (15273.0, 10051.0, 1268.0), the 4496 re-plan's start | (15505.0, 9717.0, 610.0), the old point 4 | the same |
| `spline_verts.length` | 7 | 3 | 3 |
| the round on 4501 | flying, 5 of 7 | gone | gone |

**The direction: theirs acted, ours held.** No package is involved. `Ammo::inc_time@0067d380`'s spline arm
(`67d3e6`–`67d57a`) tests the target slot with `test byte ptr [eax+8], 1` at `67d41e` and nothing else. It never
asks `is_on_map`. On `cur` 4 (`cur ≠ 0`, `cur & 3 == 0`) the round is outside the close test, so it re-plans from
point 4, its integers (15505, 9717, 610), to the plane's point and its figure's height, 177, giving three points.
Ours' `guided_closes` (`crates/sim/src/combat/fight/projectiles.rs`) asked `Sim::active`, which is live and on the
map, so it held the arc. It now asks `Sim::slot_live`, the slot's `flags & 1`.

**The landing on 4501 takes the same test.** The new spline's point 1 falls inside the close test, so the round
lands on 4501. `Ammo::do_damage@00678060:76`–`:81` clears the target pair only when `flags & 1` is clear, and
the domain it hands `check_hit` is the target type's `+0x218` (air) while the pair stands. `hit_target@00678f90`
refuses a target off the map (vslot `+0xbc`, `678fc2`). It returns 0 at `678fbc` and leaves the pair alone. So
`check_hit(AIR)` finds no aircraft and the round punctures the ground. Ours' `land` handed `check_hit` GROUND once
the target was off the map. Its ground search struck who 1's Citizen `1/1`: on 4501, `damage` 19,
`damage_frame` 4500, `damage_who` 2, `damage_o` 119, where theirs' reads 0, 0, 0, −1. The domain now takes
`slot_live` too.

**Every line agrees from 4497 to 4750** (`print_ranges <install> item5047-row094-24000.rcx run2043 4497 4750`
exits 0). Before the change, ammo parted on 4500 and units on 4501.

**The row's score** (`the_fourteenth_held_out_games_score_as_pinned`, `SCORES_FOURTEENTH[4].moved`), over 17,053
states, the original's end on 17052:

| line | as found | now |
|---|---|---|
| units, groups, guys | 4,503 | 12,003, 12,004, 12,004 |
| builds, leaders, cities | 4,503 | 12,028, 12,023, 12,033 |
| ammo | 4,500 first, 6,110 agreeing | 12,008 first, 12,123 agreeing |
| deaths | 5,736 | 12,030 |
| world | 4,504 | 12,007 |
| items, goods | 6,458, 5,183 | 16,553, 15,233 |
| walls | 17,053 | 17,053 |
| ours' end | `game_over` from 15314 | none, as theirs |

The first parting moves from 4500 to 12003, units.

**Tests.** `combat::fight::tests::a_guided_round_re_plans_on_a_target_off_the_map` (sim) and
`held_out::tests::row_94_s_round_chases_the_bomber_into_its_base_on_run2043` (rondata). The rondata test checks the
round's fields on 4500, and every ammo range on 4500, plus the units, ammo and guys ranges on 4501, against
run2043's, byte for byte.

**What is not established.** `hit_target`'s vslot `+0xbc` is read as `is_on_map` for a unit, as ours'
`Sim::struck` already reads it. This row does not exercise a building target that is live with no combat record.
Ours' `slot_live` answers `alive` for a building there, which is the original's `flags & 1`.

## 26.5 Row 94 from 12003: a gather's unplaced members walk near the building (item 5071)

**The package is the human's.** On 12002 the file groups who 0's Citizen `0/1` (`TypeIndex` 50, slot 858, at (45096,
41592), idle) and gathers it onto `0/2001`, the Senate (`TypeIndex` 438, `SENATE`) at (41088, 40608). The draws
agree on trace frames 12002 and 12003 site by site (28 and 30 game draws, run2037's trace against ours' attributed
sites), and theirs' 12004 opens on `15062642` as ours does. So the parting is a value, not a draw.

**The value diff** (units record of `0/1` on 12003, run2061):

| state 12003, `0/1` | ours before | theirs (run2061) | ours now |
|---|---|---|---|
| `orders.count`, `order.type` | 0, none | 1, 1 (`MOVE_TO`) | 1, 1 |
| `order.move` `x`, `y`; `orig_x`, `orig_y` | none | (41112, 40632); (41088, 40608) | the same |
| `orders_x`, `orders_y` | (45096, 41592) | (41112, 40632) | (41112, 40632) |
| `path.length`; the goal | 0 | 4; (41088, 40608), tolerance 192, `FINAL` | the same |
| the three waypoints | none | (42648, 41400), (43416, 40632), (44184, 40632), tolerance 384 | the same |
| `group`, `form_mod`, `tolerance` | −1, −1, 0 | 1, 50, 384 | 1, 50, 384 |
| `flags`, `unit_masks`, `idle` | 9, 10, 7 | 1, 2, 0 | 1, 2, 0 |
| position | (45096, 41592) | (45096, 41592) | (45096, 41592) |

**The direction: theirs acted, ours held.** `Group::action_gather@00700b90` is the command's one call
(`action_gather_view.rs` holds its steps, swept against the emulated original by item 3386). A Citizen is the
building's kind for any building but a University, so `0/1` reaches the spiral. No object of the player's that
gathers lies on any of the 0x78 steps round the Senate (`MOVE_289`, `0x300` apart). On the 0x79th, every member
left that is live, on the map, and not a busy gatherer while any is free joins a scratch group (`add_local`). A
scratch group with anyone in it is sent `action_move_near(b's point, 0xc0, QUEUE_NEW, 0, 0, MOVE_TO, 0, −1, −1,
0)`. Ours' `Sim::group_gather` (`crates/sim/src/groups/alarm.rs`) ended its walk at the 0x79th step with no movers,
and its SEAM named the movers' `action_move_near`. Now a Scholar, a non-gatherer, and the members left at the
0x79th step join the movers in the listing's order, and the movers walk.

**The tolerance is the call's third argument.** `action_move_near`'s `param_3` is written to the group path's
goal and to each member's own goal (`pPVar21->tolerance = param_3`, `:942`, `:1012`). `action_move_to` passes 0,
which is what ours fixed as the group path's `TOLERANCE`. `Sim::group_action_move_near` now takes it, and
`group_action_move_formed` passes 0. The goal's 192 is theirs, and the waypoints' 384 is `find_wpath`'s own.

**Every line agrees from 12001 to 12253** (`print_ranges <install> item5047-row094-24000.rcx run2061 12001 12253`
exits 0). Before the change, units parted on 12003.

**The row's score** (`the_fourteenth_held_out_games_score_as_pinned`, `SCORES_FOURTEENTH[4].moved`), over 17,053
states, the original's end on 17052:

| line | as found (item 5059) | now |
|---|---|---|
| units, groups, guys | 12,003, 12,004, 12,004 | 17,053 |
| builds, cities, deaths | 12,028, 12,033, 12,030 | 17,053 |
| ammo, world | 12,123 (first 12,008), 12,007 | 17,053 |
| items, goods | 16,553, 15,233 (first 14,916) | 17,053 |
| leaders | 12,023 (first 12,022) | 15,080 (first 15,080) |
| walls | 17,053 | 17,053 |

Eleven lines are whole. The row's first parting moves from 12003 to 15080, leaders.

**Tests.** `cities_tests::a_gather_s_unplaced_citizen_walks_near_the_building_with_tolerance_0xc0` (sim) and
`held_out::tests::row_94_s_citizen_walks_near_the_building_it_was_gathered_onto_on_run2061` (rondata). The rondata
test checks `0/1`'s order and path on 12003, and every range of every line on 12003, with its sum, against run2061's.

**What is not established.** The movers' order is the listing's (`add_local` from the last member, then the
0x79th's from the current member down), but no capture holds a gather with two or more movers, so the formation
they walk in rests on the reading. The scratch group is ours' stack group. `0/1` stands in group 1 on 12003 on
both sides, and the units, groups and guys ranges agree, but which call seats the scratch group's member is not
read here. The University's Scholar arm, the `type_avail` good test, and the stale `bp`/`bo` the `0x1a4` test reads after a chain
walk stay unbuilt, as the SEAM says.

## 27. Parity held out, fifteenth: rows 4 to 144, declared as the fourteenth (item 5061)

**The rule** (DECISIONS 166 §4, 169 §4, 172 §2, 175 §5): rows 4, 24, …, 144 of the order `Start:` counts, residue 4,
which no battery has used (the taken residues are 0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 15, 16, 17 and 18), with the
fourteenth's seats, team, length and human (§26, which are §25's): each file closes on 24,000 (`FIFTEENTH_FRAMES`),
thirty-nine rounds to 23,400, and each round on `600 r +` 6, 8 and 10 a building placed, a unit queued and a
technology researched (`building_rule`, `building_orders`), read off each row's built start. Nothing in the rule
changes; only the rows.

**Why residue 4.** Of item 5031's survey (§25), residue 4 is the one left with four rows that start in age 0 and run
every age: 14 was taken by item 5047, 2 and 19 stay refused (§26), 7 and 9 hold three such rows and 12 two. Its
every-age rows, 4, 24, 124 and 144, sit at `DIFFICULTY` 3, 0, 5 and 2. Its held rows start in ages 1, 2, 3 and 6
(rows 44, 64, 84, 104), each a start the building human was given by the twelfth or thirteenth (item 5047's check);
row 84 sits at `DIFFICULTY` 4 and the other three at 5. Printed with `RON_HELD_OUT_PRINT=15`, no row refuses.

**The seats.** The fourteenth's, which are the tenth's: tribes 20, 21, 22, 23, 11, 17, 17 and 0; on rows 4, 44, 84
and 124 the human and the added computer are team 0, and on rows 24, 64, 104 and 144 the two computers are team 1.
Every row's lobby holds two seats, and **no added nation is already seated on its row**, read off each row's own
slot 1 before the commit (item 5047's parked 5047b, which the table's test does not assert): 21 against 20, 11 against
21, 7 against 22, 0 against 23, 23 against 11, 11 against 17, 11 against 17, 21 against 0.

| row | first capture | `MAP_STYLE` | `DIFFICULTY` | ages | unit `0` | crew | builds | trains | researches |
|---|---|---|---|---|---|---|---|---|---|
| 4 | run1002 | 7 | 3 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 24 | run1127 | 22 | 0 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 44 | run1229 | 18 | 5 | 1..1 | Scout, TI 69 | 12 | 39 | 39 | 28 |
| 64 | run1307 | 7 | 5 | 2..2 | Explorer, TI 71 | 12 | 39 | 39 | 28 |
| 84 | run1369 | 18 | 4 | 3..3 | Explorer, TI 71 | 12 | 39 | 39 | 28 |
| 104 | run1432 | 14 | 5 | 6..6 | Special Forces, TI 75 | 12 | 39 | 39 | 28 |
| 124 | run468 | 7 | 5 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |
| 144 | run962 | 18 | 2 | 0..7 | Scout, TI 69 | 4 | 39 | 39 | 39 |

The crew are Citizens (TI 50); the camp is `0/2001` (building type 4) on every row; slot 1's unit `0` is slot 0's
type on every row. Row 24 is the first held-out row on British Isles (`MAP_STYLE` 22).

**The declaration is item 5061's first commit**: `HELD_OUT_FIFTEENTH_ROWS`, `HELD_OUT_FIFTEENTH_SEATS`,
`HELD_OUT_FIFTEENTH` and `HELD_OUT_FIFTEENTH_HUMANS`, held by
`the_fifteenth_held_out_eight_are_the_rows_the_rule_names_seated_and_building`; the orders by
`the_fifteenth_s_orders_are_the_tenth_s_and_a_build_a_train_and_a_research_a_round`. The battery `FIFTEENTH` is
`run2068 + k`, off `SPENT`, on `BATTERIES`, with its seam walk (`held_seams.rs`) and an empty `FALLBACK` row;
`tools/repin_held.py` takes residue 4 (`SCORES_FIFTEENTH`, DECISIONS 175 §8), and its real-table test now reads a
battery declared with no take, `[None, …]` on one line, as untaken. `ORDINALS` ends at the fifteenth and names no
sixteenth. No `item5061-*` file existed before it. Its rows are taken sums alone, one game at a time, each waited on,
and all eight pinned as found before a leaf is built off one (DECISIONS 170 §4).


## 28. Parity held out, sixteenth: the Standard map with four seats (items 5080, 5083, 5086)

The declaration and the takes are `docs/RUNS.md`' run2079, run2082 to run2086, run2089 and run2090, and the rows'
pins `held_sixteenth::SIXTEENTH_SCORES`; as found, rows 7, 47 and 87 whole, 8 taken (DECISIONS 176 §3).

### 28.1 Row 27 from 2759: a region's gatherers below zero read as the `ushort` (item 5089)

**The take** (run2091, leaders' and every line's ranges from 2755 to the row's close, 4291). On 2759 one range parts:
leaders range 311, record 2, who=2's `make_list[k]`, a Citizen offer (`t` 50, `cat` 5): `val` ours 15105, theirs 5035,
every other leaf equal. The sums' solve had fitted two single bytes in `reg_buildings`; neither was the parting.

**The direction.** Ours offered three times theirs. The offer is `create_units`' citizen arm
(`Leader::create_units@006c40a0`, `docs/AI.md` §27.2) at city 16 (the dump's `city` 6, its slot among who=2's), region 0: base 1857 (`pop` 13, `city_num` 7), `busy`
2, `q` 1, `slots` 0, so `v = b = 1857`; the tail is `256 × (80 × v / 118) >> 8` (`want_civ` 80, `queued` 9, `units`
29). Ours took `× 3/2`, `× 2`, `× 2` (no gatherers in the city) and `× 2` (no free peasant in the region): 22280 and
15105. Theirs' 5035 fits `v` 7427 or 7428, and 7428 is 1857 × 4: the two last multipliers alone.

**The rule.** Region 0's `reg_gatherers` is −1 on 2759 on both sides (the leaders line prints the slot `0xffff` and
agrees to 2758). The two region tests read it with `movzwl` and compare with `jae` (`006c507e`, `006c5091`, `006c50a6`,
`006c50ab`): 65535 is below neither 11 nor 11 halved, so neither multiplier fires. This crate read the `i32` −1 and
took both. `gatherer_region_value` now casts both slots to the stored `ushort`, as `Census::reg_u16` does for
`reg_free_peasants` (`docs/AI.md` §158). The other readers of `reg_gatherers` (`ai_make`'s and `ai_sites`' `!= 0` and
`== 0`) are blind to the sign.

**The value diff.** Row 27 (run2082): leaders 4,099 → 4,292 of 4,292, every line whole; the game is whole.
`print_ranges … run2091/map-7 2756 4291` reads 0 ranges (193 on the base). The sixteenth reads 4 of 8 whole
(`SIXTEENTH_LINE` (3, 8) → (4, 8)). Tests: `a_region_s_gatherers_below_zero_take_neither_multiplier` (sim) and
`the_sixteenth_held_out_games_score_as_pinned` (rondata); a mutation reading `reg_gatherers` signed turns the latter red.

**What is not established.** Why region 0's `reg_gatherers` is below zero on 2759: both sides hold −1, so the
decrement without a matching count is the original's and ours agrees; its writer was not read.

### 28.2 Rows 127 and 147 from 384: the land regions walked by the original's number (item 5090)

**The take** (run2092, every line's ranges from 380 to 634, row 127's file). The solve on run2079's sums fitted no
byte of the world line (Δa 2783) and only coincidences on the leaders line. On 384 fourteen ranges part, and on 385 to
392 one; from 393 to 634 none. World: eleven cells' `cell[15]`, `WData::who` (+0xf), ours 2 and theirs `0xff`
(records 595, 642, 665, 712, 735, 783, 853, 924, 995, 996 and 1011); on 385 theirs reads 2 as well. Leaders: records 0
and 1's `leader_flags` byte 3, ours `0x00` and `0x01`, theirs `0x02` and `0x03`, the economy's `dirty`
(`0x2000000`); record 2's `who..ally_mask` byte 5212; and on 385 to 392 record 0's byte 1956, `gather_stamp`
(+0x7ac), ours 368 and theirs 384: theirs reassembled leader 0's economy on 384 off that `dirty`.

**The direction.** Both sides gain City State on 382 for leaders 1, 2 and 3 (`leader_flags` `0x0f` on all three at
383 on both), and each gain fixes the borders (`Leader::gain_tech@006dcb60:1305`–`:1322`, a Civic epoch), so both
passes start from 0 on 383. Ours walked its region index 2 for 256 cells and ended none; theirs ended a region on 383
(`World::compute_reg_territory@006b0bb0:266`–`:276` raises `0x2000000` on every seated leader when a region's walk
reaches its end) and wrote the eleven cells on 384.

**The rule.** `GameDaemon::check_borders@00732060` walks `Regions`' records by number, 0 to 0x3f (`0x2200 / 0x88`),
and `World::compute_all_territory@006b5700` the same; the sea's numbers (0x40 on) are never reached, so the sea is
never walked. This crate's region indices are the order `world_from_grid` first met each number in the cell scan,
`region2` beside `region`. On this map that order is: index 0 the sea (65), 1 land 0 (no cell), 2 the original's 3
(273 cells), 3 its 1 (111), 4 its 2 (51), and 5 on its 4 on. The original's pass on 383: region 1 whole (111, the
`dirty`), region 2 whole (51), region 3 to its place 93; the eleven cells are region 3's places 109 to 242, written on
384. `World::land_regions_by_number` puts the land regions in number order, and `advance_border_pass`,
`wholesale_bordering`, `wholesale_reg_terr`, `claim_rares_from_owners` and `claim_oil_from_owners`' sort key take it.
Every map before the sixteenth met its regions in number order, so no game on disk could tell the two apart.

**The value diff.** Row 127 (run2079): leaders 14,837 → 14,886 and world 14,880 → 14,886, the game whole. Row 147
(run2086), the same map and seed, world's sums the same on 384: units 23,993, leaders 23,838 and world 23,987 → 24,001,
whole. Row 67 (run2084, East Indies, `STARTING_TECHNOLOGY 4`): leaders 4,953 → 5,080 and world 5,007 → 5,021, first
parting 411 → 5080 and 5021; its first parting is now units' 5020. `print_ranges … run2092/map-18 381 634` reads 0
ranges (22 on the base). The sixteenth reads 6 of 8 whole (`SIXTEENTH_LINE` (4, 8) → (6, 8)). Tests:
`the_pass_walks_the_land_regions_by_their_own_numbers` (sim) and `the_sixteenth_held_out_games_score_as_pinned`
(rondata); a mutation dropping the number sort turns both red.

**What is not established.** The setup scans' order (`compute_all_territory`'s) is built on the same reading and no
diff on disk has parted on it; on this map setup's start agrees either way (parked 5090a). Four walks still go by this
crate's index: the AI's candidate regions (`ai/army.rs`), the carriers' land bands (`carry_civ.rs`,
`civ_transport.rs`) and `analyze.rs`' region lists (parked 5090b).

## 29. Parity held out, seventeenth: row 29 from 6701

The declaration and the takes are `docs/RUNS.md`' run2190 to run2197 (item 5094), and the rows' pins
`held_seventeenth::SEVENTEENTH_SCORES`; as found, 6 of 8 whole (DECISIONS 178 §3).

### 29.1 Row 29 from 6701: a nuke's crater holds the heights it moves (item 5104)

**The take** (run2198, every line's ranges from 6697 to 6951, the pass's). 6699 and 6700 agree on every line. On 6701
eighteen ranges part, all of them heights: six of who=3's Citizens (TI 50, `PEASANTS`), `3/15`, `3/98`, `3/107`,
`3/114`, `3/118` and `3/128`, within 1,400 of (36300, 49900). The unit's `z` and its figure's `z` and `last_z` read
143, 83, 80, 113, 128 and 128 in ours and 158, 143, 140, 143, 143 and 143 in theirs. On 6702 the six figures'
`last_z` and `3/114`'s `z` part; on 6703 `3/114`'s `last_z`; 6704 to 6951 agree.

**The direction.** The booking had ours a state late. It is the other way round. `print_ranges … --rec units:98` on
6697 to 6703 shows `3/98` walking: 143 on both sides to 6700. On 6701 ours reads 83, and its figure `z` 99 and `last_z`
102. Theirs reads 143, 143 and 143 at the same new point, (36363, 50178). On 6702 theirs reads `z` 83 and the figure
`z` 98, the ground at the next point, and `last_z` 143, the stored `z` its `Guy::move` head copied. Ours had already
read the new ground a state before the original. The world line agrees on every state, so the ground is the same on
both sides at each state's end. What differs is when the stored heights read it.

**The rule.** On the tick to 6701 a nuke lands among them. `Ammo::do_damage@00678060`'s nuke arm calls
`Nuke::add_nuke@0092ba30`, whose tail, `TerrainOut::terraform_for_nuke@00869ca0`, lowers `master_land_heights` under
the crater (item 5063, §26's thirteenth). It refreshes no unit. A unit's `z` (`ObjectData +0xc`) and each figure's `z`
and `last_z` (`GuyData +0x14`, `+0x70`) are stored fields. They are written at the unit's next
`Unit::set_new_location@005f8d20` and `Guy::set_new_location@005d86f0`, and at `Guy::move@005d9240`'s head
(`last_z = z`) (`docs/COLLISION.md` §3.3, item 4660). This crate reads them live off the ground and holds a height
only where it differs. Before this item it held heights for `Wall::init`'s terraform alone. `Sim::hold_heights` is
`wall_init_z`'s hold, split out, and `Sim::nuke_land` now takes a `height_snapshot` before the crater and holds it
after. `3/114` stood still on 6702, so its `z` stayed held a state longer, as theirs did.

**The value diff.** Row 29 (run2191): units and guys 9,607 → 9,610 of 9,610, the game whole. `print_ranges …
run2198/map-7 6697 6951` reads 0 ranges (18 on 6701 on the base). On 6701 units range 11173, record 98, `z` ours 83
→ 143, theirs 143; guys range 2852, record 98, `z` 99 → 143 and `last_z` 102 → 143, theirs 143 and 143. The
seventeenth reads 7 of 8 whole (`SEVENTEENTH_LINE` (6, 8) → (7, 8)), and joins `SPENT` at this leaf (DECISIONS 170 §3). Tests:
`row_29_s_citizens_keep_their_height_over_a_nuke_s_crater_on_run2198` (rondata: the blast on the tick to 6701,
`3/98`'s held `z` and its figure's held `z` and `last_z`, theirs' units sum 2035516494 and guys sum 688905157 on
6701) and `the_seventeenth_held_out_games_score_as_pinned`. A mutation that drops the hold in `nuke_land` turns the
former red (`left: None, right: Some(143)`).

**What is not established.** The shooter and the landing point were not read. Which of the six Citizens stand on a
cell chain does not matter here, since the crater refreshes none. `Wall::init`'s refresh does depend on the chain.
§26's row 97 crater (run2050) was already whole with the ground read live. Its units first read the new heights on
4530, eleven states after the blast, and no unit stood in it unmoved; the score tests on the gate hold it.

## 30. Parity held out, seventeenth: row 109 from 2551 (item 5106)

**The word.** Row 109 (run2195's sums, `gamelog-run1467-greatsahara-information-melee-start`'s lobby, three seats:
the human, Napoleon who 1 and Ivan who 2) parted on units, builds and leaders on 2551, and on every line but walls
after. Run2199's ranges (2547 to 2801), read by item 5105 (`docs/journal/2026-12-07-item-5105.md`), give the value
diff on 2551:

| record | field | ours | theirs |
|---|---|---|---|
| units, `1/59` (TI 50 Citizen, land) | `order.type` | 7 (gather) | 6 (build) |
| | `order.target` | `ox` 2002 (Farm, TI 417) | `ox` 2026 (Space Program, type 542) |
| | `unit_masks` | 262152 | 263176 (`+0x400`) |
| builds, `1/2002` | `gather_down` | 59 | −1 |
| leaders, record 1 | `leader_flags` byte 3 | `0x00` | `0x02` (`0x2000000`, the economy's `dirty`) |

**The direction.** Theirs acted: `Wall::process@00640450`'s site recruiter fires for `1/2026` on 2550 ((2550 +
2026) & 31 = 0) and hands the nearest citizen not busy a bare `add_build_order(QUEUE_NEW, 0)`; a gatherer is not
busy. The leader's bit is the effect: the farmer leaving raises it. Ours' recruiter ran too and wanted five against
five helpers.

**The rule.** The recruiter wants `max(4, helpers)` builders plus one for each rival's unbuilt wonder of the same type
ahead of this site but under twice its progress (or under `0.35`). Progress is `job_counter / construct_time(0)` on
both sites, and `construct_time(0)` is Build vslot `+0x18c`, `BuildData::construct_time@0062d5c0`: the stored
`constr_time` with the live terms applied (the American first wonder, the Hanging Gardens, the President near, the
Iroquois senate). On 2550 Napoleon's `1/2026` is at 152,313 of 1,080,000 (0.1410). Ivan's `2/2035` is at 137,000 of
a stored 1,200,000 (0.1142, behind) and a live 902,255 (1,200,000 × 100 / 133, his President near; 0.1518, ahead and
close). Theirs counts one rival and wants six. Ours read the stored clock, counted none and wanted five.
`Sim::rival_wonders` (`crates/sim/src/cities/site_recruit.rs`) now reads `Sim::construct_time_of` on both sites, the
function `do_construct` already uses; its floor of 1 retires the zero-clock arms.

**The score.** Row 109 (run2195, 9,658 states): eleven lines whole, units, builds, groups, guys, cities, items, goods
and world 2,551–3,499 → 9,658, ammo 9,376 and deaths 6,868 → 9,658; leaders 2,551 → 5,977, the first parting 2551 →
5977 on leaders alone. The other seven rows did not move. The seventeenth reads 6 of 8 whole still.

**Tests.** `a_wonder_site_counts_a_rival_ahead_on_the_live_clock_and_pulls_a_gatherer` (sim): two rival sites of one
wonder type, the rival behind on its stored clock and ahead once its owner's President stands by it; the recruiter
takes a gathering citizen off its farm only then. `tools/mutate.py` putting the rival's quotient back on
`constr_time` turns it red (exit 101). The pin is `SEVENTEENTH_SCORES[5].moved`, held by
`the_seventeenth_held_out_games_score_as_pinned`.

**What is not established.** The quotients are compared as exact rationals; the original's are `float`, and a site
pair whose rounding lands on the other side of a bound is not reached by any diff (the SEAM in `rival_wonders`). Row
109's leaders part on 5977, past run2199's ranges (2801); ~~no ranges on disk reach it~~ (run2215 does: §30.1).

### 30.1 Row 109 from 5977: a held Supercollider's market clamp (item 5108)

**The word.** After item 5106, row 109 (run2195) agrees on eleven of twelve lines to its last state and leaders part on
5977 (sums ours 1805489724, theirs 1580504841). The drain's solve fitted two one-byte changes, `reg_buildings` in
records 0 and 2, 0 → 205; both were Adler aliases. Run2215 (`--end-frame 6227`, `RNG_FROM=5973`, row 91's defines)
gives the value diff on 5977, one record, two `LeaderDataEncrypt` words:

| record | field | ours | theirs |
|---|---|---|---|
| leaders, record 1 (Napoleon, who 1) | `bucket[2]` (wealth) | 6411 | 6461 |
| | `bucket[5]` (oil) | 10066 | 9966 |

The offset holds unchanged to 5990; 5974 to 5976 agree on every line.

**The direction.** Theirs acted: a hundred oil sold for fifty wealth, on a frame that spends no extra draw. On 5976
Napoleon's `production_ai` is at its Setup step, which ends in `Leader::market_speculation@006c8110` (ECONOMY §13).
His knowledge bucket is 184, under 200, so tier 1: a good sells when its unescrowed pile clears 1000 and its sell
price clears 37. Both sides sell food, timber and metal at 59, 59 and 58 (6235 → 6411). Oil's own price is 52 and
its flux −16, a sell price of 36 in ours, short of 37. Theirs sold it at exactly 50.

**The rule.** `LeaderData::calc_market_prices@006dc2a0`, after the three floors, on `has_wonder(this, 0x21d)` (the
Supercollider): the buy price `min SUPER_BUY`, the sell price `min SUPER_BUY − 1`, the buy price `max SUPER_SELL +
1`, the sell price `max SUPER_SELL`, in that order. `SUPER_SELL` ships as 50 and `SUPER_BUY` as 125. Napoleon holds
a finished Supercollider on 5976 (`Sim::wonders_held` bit 15) and not on his call at 5776, so oil sells at 50.
`Sim::calc_market_prices` (`crates/sim/src/ai/ai_make.rs`) now carries the clamp on `wonders_held`. The SEAM that
stated it held `PlayerTech::wonders` had no writer, and that clause had gone stale. ECONOMY §12.5 is struck.

**The score.** Row 109 (run2195, 9,658 states): twelve lines whole, leaders 5,977 → 9,658, first parting 5977 →
none. The seventeenth reads 8 of 8 whole (`SEVENTEENTH_LINE` (7, 8) → (8, 8)); the other seven rows printed their
pins unchanged.

**Tests.** `a_held_supercollider_sells_oil_at_super_sell_under_the_tier_price` (sim): row 109's buckets, prices and
fluxes on 5976. Without a Supercollider, oil prices at (88, 36) and is not sold. With one held, it prices at (88, 50)
and sells, and the buckets are theirs' 5977. `tools/mutate.py` dropping `sell = sell.max(ss)` turns it red (exit 101).
The pin is `SEVENTEENTH_SCORES[5].moved`, held by `the_seventeenth_held_out_games_score_as_pinned`.

**What is not established.** The buy half of the clamp, and the sell price's ceiling at `SUPER_BUY − 1`, are not
reached by any diff: no trade on disk prices over 124 or buys under 51 with the wonder held. Which side of the
frame the Supercollider's completion falls on is ours' reading (`wonders_held` between 5776 and 5976). No line
dumps the market's `price` or `flux` (`Game::market`), so a price walk could still part unseen.

## 31. Parity held out, eighteenth: the Huge map with eight seats (item 5103)

**The rule** (DECISIONS 178 §5; Ramon's word of 2026-12-07): residue 12's eight rows, the last of the row rule (rows
12, 32, …, 152: one Nile Delta, three East Indies, two Great Sahara, two Great Lakes), on `MAP_SIZE` 5 (Huge, 90 by
90) with eight seats, four teams of two, to 24,000 with the fifteenth's human (`building_rule`, `building_orders`,
thirty-nine rounds to 23,400). The seats are the lobby's own two and the six nations item 5100's Huge lobbies add
(`by_size::ADDED_TRIBES`: Americans, Indians, Germans, French, Chinese, Egyptians), teams 0, 1, 0, 1, 2, 3, 2, 3 by
place: the sixteenth's four, then two more pairs. No row's lobby holds more than two seats, so every row takes all
six. Before it, nothing on disk played more than four seats past state 0.

**The declaration is item 5103's first commit** (`d407f799a`, pushed before any file): `held_eighteenth.rs`,
`EIGHTEENTH_EIGHTS`, `HELD_OUT_EIGHTEENTH` and `EIGHTEENTH_HUMANS`, printed by `RON_HELD_OUT_PRINT=18` and held by
`the_eighteenth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats`. Every row builds in this crate's map chain at
90 by 90 and gives the rule a human; none refuses. `Fours` takes slices for it, the sixteenth's and the seventeenth's
unchanged. The battery `EIGHTEENTH` is `run2205 + k`, off `SPENT`, on `BATTERIES`, with its seam walk and an empty
`FALLBACK` row; `repin_held.py` takes residue 12; `ORDINALS` names the nineteenth.

**As found, 1 of 8 whole** (`EIGHTEENTH_LINE` (0, 0) → (1, 8); runs 2205 to 2212, `docs/RUNS.md`). Each row's
first parting, ours then theirs:

| row | map, start age | run | states | whole | first parting |
|---|---|---|---|---|---|
| 12 | Nile Delta, 0 | 2205 | 24,001 | 2 | units 12280 (3577975538, 824742817) |
| 32 | East Indies, 4 | 2206 | 4,680 (closed on 4679) | 1 | units 0 (649169129, 2281731070); the rest from 3670 |
| 52 | Great Sahara, 2 | 2207 | 4,685 (closed on 4684) | 1 | world 2637 (2940976891, 3055140636) |
| 72 | Great Lakes, 5 | 2208 | 6,154 (closed on 6153) | 1 | units, leaders 5254 (484536694, 358773072; 118177947, 3216195737) |
| 92 | East Indies, 6 | 2209 | 24,001 | 1 | units 0 (984888535, 2617450476); world 3503 |
| 112 | Great Lakes, 5 | 2210 | 13,014 (closed on 13013) | 1 | ammo 8043 (1895796068, 1785237222) |
| 132 | East Indies, 8 | 2211 | 11,846 (closed on 11845) | 1 | units 0 (3947756331, 1286334016); leaders 1134 |
| 152 | Great Sahara, 0 | 2212 | 7,517 (closed on 7516) | 12 | none |

- **The three East Indies rows part on units at state 0**, as item 5101's census did at this size; they are pinned
  as found there. **Item 5101 landed before this item's gate and moved all three** (`moved`): units agree to 3670,
  7030 and 3465, and the first partings are now 3670 (units and leaders), 3503 (world) and 1134 (leaders). The
  line stays 1 of 8 whole.
- **The game's end** (`GAME_END` (63, 64) → (64, 70)): row 152 ends on the original's tick. Rows 32 and 52 end late
  in ours (4695 and 4732), rows 72 and 112 early (6061 and 12544), and row 132 is not over in ours by 11845.
- **The strata** (`AS_FOUND_BY_START_AGE`): first-age (25, 41) → (26, 43), later-age (14, 39) → (14, 45).
- **The takes' length and size.** The eight ran 12:27 to 14:39 −05:00, one at a time, every one `success` on lane 1
  with no relaunch and no page fault. The two that ran to 24,000 took 1,751 s (Nile Delta) and 1,784 s (East Indies),
  about 11 frames a second, against the seventeenth's 965 s for a 12,800-state Standard game. The take directories
  hold 186 MiB to 5.4 GiB (run2211, 11,846 states), 15.2 GiB together by `du`.

**What is not established.** Whether the five rows that part past state 0 part on one rule or several: no leaf is
read before the last pin (DECISIONS 170 §4), and every row holds sums alone. The solves are in item 5103's journal.

## 32. Parity held out, eighteenth: row 72 from 5254 (item 5109)

**The word.** Row 72 (Great Lakes, age 5, run2208's sums, 6,154 states) parted on units and leaders on 5254.
Run2225's ranges (5250 to 5504), `print_ranges … --rec units:88` and `--rec leaders:2` over 5250 to 5254, agree
whole through 5253. On 5254:

| record | field | ours | theirs |
|---|---|---|---|
| units, `2/88` (TI 120, Marine Riflemen, land; slot 1358) | `damage` | 11 | 1 |
| | `damage_frac` | 3 | 0 |
| | `damage_frame` | 5253 | 5213 |
| | `damage_o`, `damage_who` | 52, 2 | 64, 5 |
| leaders, record 2 | `hits_current_frame` (byte 2644, `+0xa5c`) | 6 | 5 |
| | `damage_current_frame` (byte 2646, `+0xa5e`) | 2 | 1 |

**The direction.** Ours acted: one extra `do_damage` blow on 5253, who=2's attacker on who=2's own unit, W1 adding
one to the same leader's hits and damage (`docs/LEADERS.md` §3.2). The blow is a round's, through `Sim::land`: who=2's
Greyhound `2/52` (TI 217, at 60600, 38040) fires point blank at who=5's Marine Riflemen `5/206` (at 60579, 38052),
and `2/20`'s round, landing earlier in the same tick, kills `5/206`. `2/52`'s round then finds no target, and
`check_hit` searches round its landing. Ours left the shooter out of that search and found `2/88`, 90 away;
`2/88` was hit for 10.

**The rule.** `Ammo::check_hit@00678d90` searches `SEARCH_ALL`, or `SEARCH_NON_FRIENDLY` for a non-missile aircraft.
It gives `find_unit` the round's `who` and nothing to skip, and `ObjectsData::find_unit@0065ca80` tests no object
against the searcher. So the nearest unit to the landing is found, the shooter included. `Ammo::do_damage@00678060`
`:98`–`:100` sends a pair equal to the shooter's to the puncture arm, two draws (COMBAT §39.4, built for a building
by item 4749). `Sim::check_hit` (`crates/sim/src/combat/fight/projectiles.rs`) no longer skips the shooter. The splash
arm reads the found pair only as the round's own target and skips the shooter at `6787be`, as `splash_enters`
already did. The draws were not read from the trace; what shows them is indirect. Before the fix, ammo, guys and
planes' `cruising_alt` parted from 5255 on units nowhere near `2/88`. After it, all twelve lines agree to 5611.

**The score.** Row 72 (run2208): units 5,254 → 5,611, leaders 5,254 → 5,623, builds 5,260 → 5,614, ammo 5,255 →
5,612, deaths 5,258 → 5,614, groups 5,277 → 5,611, guys 5,255 → 5,612, cities 5,282 → 5,633, goods 5,742 → 5,880,
world 5,258 → 5,612, and items 5,834 → 6,154, whole. The first parting moves from 5254 to 5611 (units and groups),
and ours' end from 6061 to 6138. **Row 32 (run2206) closes whole**, 4,680 of 4,680 on every line; its first parting
3670 (units and leaders, the parked leaf of item 5110) moves to none. The same rule closes it; its value diff on 3670
was not read here. The eighteenth reads **2 of 8 whole** (`EIGHTEENTH_LINE` (1, 8) → (2, 8)). It joins `SPENT` at this leaf
(DECISIONS 150 §1, 170 §3): row 32 is found parted and whole now, the second key's (169 §10), so the battery folds
into `Parity:`. Rows 12, 52 and 152 did not move.

**Tests.** `row_72_s_greyhound_finds_itself_when_its_target_has_gone_on_5253` (rondata) plays row 72's file to 5254.
It holds `5/206` gone and `2/88` at theirs: health 164, `damage_frac` 0, `damage_frame` 5213, `damage_o` 64,
`damage_who` 5. `tools/mutate.py` putting the shooter skip back turns it red (exit 101), reading ours' old `(154, 3,
5253, 52, 2)`. The pins are `EIGHTEENTH_SCORES[1]` and `[3].moved`, held by the eighteenth's two score tests.

**What is not established.** Row 32's own leaf on 3670 was not printed; that the shooter rule is what closed it rests
on the score alone. The puncture draws on 5253 are inferred from the twelve lines agreeing afterwards, not counted
on the trace. An air shooter's round, searching `SEARCH_NON_FRIENDLY`, could not find its shooter before or after
this item; no diff reaches that arm.

### 32.1 Row 72 from 5611: the muster's enemy search keeps the last of a tie (item 5117)

**The word.** Row 72 (run2208's sums) parts on units and groups on 5611. Run2238's ranges (5607 to 6153,
`docs/RUNS.md`) agree on every line from 5608 to 5610. On 5611:

| record | field | ours | theirs |
|---|---|---|---|
| groups 320 (who=5, army 2, 6 units) | `ox`, `oy` | 61961, 38920 | 61939, 38170 |
| | `o_angle` | 1605566464 | 1706491904 |
| groups 328 (who=5, army 4, 75 units) | `ox`, `oy`, `o_dist` | 61961, 38920, 222 | 61939, 38170, 216 |
| | `o_angle` | 1605566464 | 1706491904 |
| units, the 61 members' `order.move` (e.g. record 20, `5/20`) | `x`, `y` | 61224, 39672 | 61080, 38808 |

**The direction.** Both sides acted. Each re-forms both armies on 5611 (`order_num` 4 → 6 and 21 → 23), and the order's
point differs. `RON_DEBUG_ARMIES` on the solve walk shows both armies at status 18 (forming and marching) on who=5's own
building `5/2024` at (63840, 40800), hurry 1, muster (80, 50). `Army::do_forming@006f43c0` orders at the muster cell's
centre projected `0xc0` along `muster_angle` (`do_forming_steps`). Ours' point is cell (80, 50)'s centre (61824, 38784)
plus (137, 136); theirs fits cell (80, 49)'s centre (61824, 38016) plus (115, 154), the same 192 along a steeper angle.
So the original's `find_muster_spot` put the muster at (80, 49) on 5611, and ours at (80, 50).

**The leaf.** The target is a friend's city, so `Army::find_muster_spot@006f5cc0` walks the city's chain. At the first
element that is damaged and under attack, `5/2037` at (63360, 39552), it asks `find_unit(point, SEARCH_ENEMY, who,
0x900, 0x200, FILTER_COMBAT, …, FILTER_DOMAIN, 0, 0)` and musters at the found unit's cell (`MusterView::find_combat`).
A probe (`RON_PROBE_MUSTER`, one commit, reverted whole as `a094802c6`) printed the candidates on the 5611 tick. Two of
who=2's units stand at `vector_dist` 1932 from the element: Marine Riflemen `2/19` at (61848, 38424), cell (80, 50), and
`2/151` at (62040, 38280), cell (80, 49). Ours' `Sim::nearest_enemy_attacker_in` scans storage order and keeps the first
of a tie, `2/19`. `ObjectsData::find_unit@0065ca80` compares with `<=` on both of its walks, so a tie goes to the last in
walk order. `Sim::find_unit_walk`, with the same filters, returns `2/151`, theirs' cell. This is parked 4691a's walk
order (`docs/ARMY.md`, "What is not established"), and row 72 is the first walk known to reach it.

**Not built here.** The context passed 200 k before the build began (DECISIONS 134 §9). The build is one change:
`nearest_enemy_attacker_in` walks `find_unit_walk` with its own filters (enemy by `valid_search` 3, land, attack and the
combat role, `0x900`). `find_target` beside it already does (item 4794). Its killer is a row 72 test played to 5611,
holding groups 320 and 328's `ox`, `oy` at (61939, 38170), with a mutation that keeps the first of a tie.

**What is not established.** That the walk order alone closes 5611: the probe shows `find_unit_walk` naming theirs'
cell, but the twelve lines past 5611 were not walked on it. `find_unit`'s `0x200` region test (`param_6 & 0x200`: the
candidate's cell region equal to the element's, on both walks) is read, not built; whether the two tied units stand in
the element's region was not printed.

### 32.2 Row 72 closes whole: the muster's enemy search on `find_unit_walk` (item 5121)

**The build.** `Sim::nearest_enemy_attacker_in` (`crates/sim/src/ai/army/muster.rs`) now asks `find_unit_walk` with its
filters unchanged: alive and on the map, not gaia, an enemy of `who`, the domain when one is given, an attack and the
combat role. The walk is `find_unit@0065ca80`'s: the lists by leader and `o` while `total_units` is under the ring's
`circle_radius`, else the ring's cells, each compared `<=`, so a tie goes to the last. The scan it replaces took storage
order and kept the first. Its other caller, `nearest_enemy_attacker` in `spells/cast.rs`, reads only `is_some`, which
the order does not change.

**The value diff.** On 5611, against run2238's ranges:

| record | field | ours before | theirs | ours now |
|---|---|---|---|---|
| groups 320 (who=5, army 2) | `ox`, `oy` | 61961, 38920 | 61939, 38170 | 61939, 38170 |
| groups 328 (who=5, army 4) | `ox`, `oy`, `o_dist` | 61961, 38920, 222 | 61939, 38170, 216 | 61939, 38170, 216 |

**The score.** Row 72 (run2208's sums) closes **whole**: all twelve lines agree on 6,154 of 6,154 states (units and
groups 5,611, builds and deaths 5,614, ammo, guys and world 5,612, leaders 5,623, cities 5,633, goods 5,880, items
6,154, all → 6,154). The first parting moves from 5611 to none, and ours' end from 6138 to none. The eighteenth reads
**4 of 8 whole** with item 5119's row 52 (`EIGHTEENTH_LINE` (3, 8) → (4, 8) on the merged tree; (2, 8) → (3, 8) on
this item's base). Rows 12, 32, 52 and 152 held their pins on the base, and so did rows 92, 112 and 132. Row 72 is
over in ours on 6154, the original's tick, where it ended early on 6138: `GAME_END` (67, 70) → (68, 70) on the merged
tree.

**Tests.** `row_72_s_muster_keeps_the_last_of_a_tied_enemy_on_5611` (rondata) plays row 72's file to 5611 and holds
groups 320 and 328 at theirs' `ox`, `oy` and 328's `o_dist`. `tools/mutate.py` putting back the storage-order scan with
its strict compare turns it red (exit 101), reading ours' old (61961, 38920). The pin is `EIGHTEENTH_SCORES[3].moved`.

**What is not established.** `find_unit`'s `0x200` region test is still unbuilt. Row 72's whole score says the two tied
units' regions did not decide 5611, but no walk is known to need the test. That the walk order changed none of the
muster's four earlier calls in this game (4832, 4879, 5038, 5309) rests on the score, which agrees through them.

## 33. Parity held out, eighteenth: row 52 from 2637 (item 5111)

**The leaf, both sides** (row 52, Great Sahara, age 2, Huge; run2207's sums, run2222's ranges from 2633 to 2887).
`print_ranges … run2222 2633 2637 --rec world:1925`: cell 1925, at (35, 21) on the 90-by-90 map, reads `flags`
0x80, `who` 3, `blocked` 13 and `solid` 13 on both sides from 2634 to 2637. Its byte 18 is `bad` (`WData +0x12`, the
cell's count of `BAD_PATH` tiles), 15 on both sides to 2636, then ours 15 (0x0f) and theirs 16 (0x10) on 2637. The
`mask` record's byte 60767 is the high byte of tile word 30383, tile (143, 84) at 360 tiles a row, and its bit 0x20 is
the word's `0x2000`, `BAD_PATH` (`World::set_bad_path@006b4610`). The word reads ours `0x4107`, theirs `0x6107`:
`BLOCKED`, `CITY_RADIUS`, a building's object bits and the behind bit 0x4, with `BAD_PATH` in theirs alone. The two
leaves are one fact: one already-blocked tile took `BAD_PATH` on 2637 in the original and not in ours. Nothing else
parts on the ranges from 2633 to 2887.

**What can set it.** The cell's `blocked` does not move, and the tile is not ocean (`mask & 0x30` is 0), so the
dock's margin in `BuildType::mask_me` cannot set it. In a running game `World::set_blocked_at@006b4900` is the only
other writer of `+0x12`: `adjust_for_blocking` and `Docks::remask_docks` are the rest, and the first is map
generation's. Its neighbour loop sets `BAD_PATH` on all eight neighbours whenever it blocks, whether or not the tile
was blocked before. A tile it blocks loses its own bit. An env-guarded probe on ours (reverted whole) shows who=3's
type-16 building with its corner at (140, 81), 4 by 4, blocking (143, 84) on 1745. That is the walk's last tile, so
the tile loses its bit. Who=3's city with its corner at (141, 85), 7 by 7, was masked on 986, and it touches nothing
on the tile after.

**The writer: a packet.** Run2230 is the original's state at logger frame 2636, before the tick that writes 2637.
There the tile reads `0x4107` and the cell's `bad` 15, as ours does. `step4.py --entry 65dce0` (`Objects::process_all`)
with `--watch` on the tile's word logs three writes of `0x6107` from `set_blocked_at+0x1cb` (the neighbour arm),
then `Wall::mask_city`. Hooks on `Wall::mask_me` and `BuildType::mask_me` give eight calls, every one
`Wall::mask_me(1, REGEN_NONE)` from `Build::close+0x2f1`. `GameDaemon`, `Leaders::process_all`, `strategy_all`
and `end_process_all`, `Armies::process_all` and `Objects::inc_time` write nothing there.

**The rule** (`Build::close@00628980:163`–`:209`). When a city building closes (`SubObjectData::flags & 0x20`), the
arm runs `close_city` and `Region::fix_borders`. It then walks every leader slot in order, and each building of that
leader from object 2000 up that is in use (vslot `+0xc`), active (`+0x4c`, `WallData::is_active`, `flags & 4`) and a
city. It hands each to `Wall::mask_me(1, REGEN_NONE)`. That is the whole mask: `BuildType::mask_me`'s footprint walk
with its `set_blocked_at`s and road arms, then `mask_city`'s circle. The closing city's own unmask, inside
`Wall::close`'s `mask_me(0, REGEN_SIMPLE)`, clears only its own circle. Ours re-laid each other city's circle alone
(`mask_city`) from inside the unmask. So who=3's city never re-blocked its top row, (142..144, 85), and never gave
(143, 84) its bit back. `Sim::remask_other_cities` is now the loop, called in `close_building_for`'s city arm after
`close_city` or the border fix, and `mask_building`'s unmask clears its own circle and nothing else.

**The value diff.** On 2637: world range 1949, record 1925, `cell` byte 18 (`bad`) 0x0f → 0x10, theirs 0x10; range
8124, `mask` byte 60767 0x41 → 0x61, theirs 0x61. `print_ranges … run2222 2634 2643` reads 0 ranges (2 on 2637 on
the base, 2 a state to 2643). Row 52's world line agrees 2637 → 3343 states. Its first parting moves 2637 (world) →
3315 (units), where its units line already parted on the base. Every other line holds its base's count. Row 92
(run2209, East Indies, age 6) moves too, its world line 4,211 → 8,788 and its first parting 3503 (world) → 6979
(groups). Its leaf at 3503 was the same byte, item 5115's booking. The eighteenth's other six rows print their pins,
and it stays 1 of 8 whole. Test: `a_city_s_close_remasks_the_other_cities_whole` (sim). `tools/mutate.py` dropping
the call exits 101, the killer red on `the kept city's re-mask sets it again`.

**What is not established.** Which city closed on tick 2636 was not read; the hooks give the eight re-masks and not
the caller's `this`. Whether the closing city's own object still answers vslot `+0xc` there was not read on the
listing. Its cells agree on both sides, so it is not re-blocked. Ours excludes it by `alive`, which the close has
already cleared. A silent close (reason 5, a transfer) of a city runs the loop too, in the original as in ours now,
where ours re-laid the circles only on an ordinary close before. No take reads that arm, and the score tests on the
gate are its check.

### 33.1 Row 52 from 3315: the Russian Cossack arm, read live (item 5119)

**The leaf, both sides** (run2242's ranges from 3311 to the original's close on 4684). `print_ranges … run2242 3311
3316` on the base: 3312 to 3314 agree on every line. On 3315 one range parts, units record 19, `6/19`: `damage` ours
61, theirs 69, from 8 on both on 3314, and `damage_frac` 14 on both. `6/19` is a **Trebuchet** (TI 266, TY 216,
land, packed, `HITS` 120). The solve's one byte, +8, was this.

**The blows** (an env-guarded probe on ours, reverted whole). On the tick that writes 3315 three blows land on
`6/19`: the Rusiny Lancer `1/27` (TI 224, TY 174, land, Raid stance; `rech` 0 → 22) for 35 whole, and two Elite
Javelineers' rounds (`1/30` and `1/28`, TI 84) for 8 + 10/16 and 9 + 10/16. Theirs is 8 whole more with the same
fraction, so one blow was larger by a whole 8. The Lancer at 125 % is `(25 + 100) × 35 / 100` = 43, which is +8.

**The rule** (`ObjectData::get_damage@00644130:448`–`:458`, §6 step 25 of `docs/COMBAT.md`). The arm asks
`russian_cossack_damage != 0` (25 in `rules.xml`), `has_tribe_bonus(0xd)` of the attacker's leader (`this +0x9`),
the attacker a unit made at the Stable (`0x1ac`), and the target supply or of a siege type. The Rusiny Lancer is the
Russians' Stable unit (`TRIBE_MASK`, `WHERE Stable`). Ours carried every input but the first:
`combat::Modifiers::russian` had no writer anywhere in the crate, so the arm never fired. `Sim::mods_of` now asks
`has_tribe_bonus(0xd)` on the blow, beside the Japanese `0xf` it already read live (item 3590).

**The value diff.** On 3315: units range 18889, record 19, `damage` 61 → 69, theirs 69. `print_ranges … run2242 3311
4684` reads **0 ranges** on every state to the close. Row 52 (run2207) agrees on all twelve lines for 4,685 of 4,685
states: units 3,315 → 4,685, and every other line from its 3343-to-4085 count to 4,685. **The row is whole**, and the
eighteenth reads 3 of 8 (`EIGHTEENTH_LINE` (2, 8) → (3, 8)). Test: `a_russian_owner_s_blow_carries_the_cossack_bonus`
(sim).

**What is not established.** The arm's other inputs (`IS_STABLE_MADE`, the target's siege and supply flags) were not
read against the listing here; the whole game agreeing is their check on this row. `Modifiers::gunpowder` (§6
step 1) and `Modifiers::wellington` (step 12) have no writer either (parked 5119a).

## 34. Parity held out, eighteenth: row 112 from 8043 (item 5112)

Row 112 (Great Lakes, age 5, the Huge map with eight seats; run2210's sums, 13,014 states; run2226's ranges from 8039
to 8293). **The leaf is an Air Defense Gun's flak round, and its node had no launch row.** On 8043 ammo record 33,
`rolling..start_roll_angle`, parts alone (`print_ranges … run2226/map-14 8039 8043 --rec ammo:33 --all`): the round
was born on 8042 (`cur_time` 1), `owner` 6, `o` 2090, `num_guys` 0, at `1/53` (`whom` 1, `ox` 53), `flags` 18 on both
sides. `o` 2090 is a building, not a missile: a probe on the walk (one commit, reverted whole) names it who=6's
`AirDefense` (build #109, `AIRDEFENSE` `0x20b`) at (7296, 38208), stored `z` 71, its `Wall::inc_time` cycle 20 and 10
frames with one release, the `FlakShell` (piece 60163) on node 0 at frame 2 — the Radar's release (§13.5,
`docs/COMBAT.md` §84) — and **an empty `launch` list**. `WALL_LAUNCH` held the Radar's row and the SAM's three; for any
other node `Sim::wall_round` leaves from the building's centre at its `z`. It carries no `seam!`, which is why the seam
walk named nothing on the row: the fallback here is `launch.unwrap_or((0, 0, 0))`, not `launch::fallback`.

Theirs leaves from (7397, 38107, 258): the building plus **(+101, −101, +187)**, the Radar's shape at the package's
fixed `angle` `0x20000000` (its (+136, −136, +227)), shorter and lower. `COMBAT.md` §84 listed the Air Defense Gun's
vector as not established. The row is now `WALL_LAUNCH`'s first, and the loader's test asks every node an anti-air
cycle releases from for its row (`load::tests::the_radar_air_defense_winds_up_on_its_unit_s_packet`, red without it on
`launch: []`).

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 112 | ammo 33 (`6/2090`'s round), 8043 | `launch_x`, `launch_y`, `sz` | 7296, 38208, 71 | 7397, 38107, 258 | as theirs |
| 112 | ammo 33, 8043 | `land_x`, `land_y`, `total_time` | 7952, 37536, 4 | 7915, 37549, 3 | as theirs |
| 112 | ammo 33, 8043 | `angle`, `v1z`, `dx` | 403177472, 1130314138, 1131071176 | 375652352, 1130303624, 1132317299 | as theirs |

`print_ranges … run2226/map-14 8040 8293` finds **0 ranges differing** over the take's whole window (on the base: one
on 8043, four over 8044 to 8049). Against run2210's sums the row's first parting moves **8043 → 8696** (units,
ours 1286180965 against 702798613): units agreeing 8,627 → 8,696, ammo 8,588 → 8,698, leaders 8,698 → 8,701;
builds, guys and world stand on 8697, groups 8710, deaths 8711, cities 8715, goods 8998, items 9839. Not whole. Not
read: 8696 lies past run2226's 8293, so its next word needs a ranges take from 8692.

*Diff-backed*: the row, by run2226's 254 states. *Read, not diffed*: that the vector holds at any `angle` other than
the package's fixed one (the cycle's package carries no other), and that the Air Defense Gun has no second node in any
age (the shipped art's `<UNIT>` names node 0 alone).

### 34.1 Row 112 from 8696: the sortie's air-defense search walks cells (item 5116)

run2236 is row 112's file from 8692 to the original's close on 13013 with every line's ranges (`RNG_FROM=8692`,
`RNG_MASK=0xfff`). **The leaf is the computer's sortie, and its air-defense search's radius.** 8693 to 8695 agree on
every line. On 8696 ten units records part on `orders.count` (ours 0, theirs 1) and `guys.length` (ours 1, theirs 17):
records 34, 45, 63, 77, 88, 99, 105, 114, 123 and 127, each who=2's Biplane (TI 287), each inside who=2's Airbase
`2/2025` (`inside_up` 2025). Theirs' order is one `AIRPATROL` to (63840, 30048), home 2025. On 8697 `2/63` leaves the
base in theirs (`inside_up` −1, `path.length` 1, `pitch` 0x40000000), and builds record 2025's `inside_down` is 77
against ours' 63. **The direction**: theirs acted, ours made nothing. `(8695 + 2025) % 32 == 0`, the base's sortie
phase (`Object::do_launch@0064f3b0`, item 4736, §12.3).

A probe on ours' sortie (three commits, reverted whole) printed every candidate on 8695. Ours' best was who=1's wonder
`1/2041` (19968, 21504) at 172: 1000 × 10 (who=2's team holds 0 wonder points against the enemies' 37) / (44256 / 768 +
1). That is past the planes' reach of 16,500, so all ten are cleared and none goes. Next is who=2's own Metropolis
`2/2012` at (63840, 30048), alive and under attack, damage 0: 2000 / (8456 / 768 + 1) = 166, in reach. That is
theirs' order. Ours scored the same on every phase from 8471. Theirs sent none on 8663 and all ten on 8695. Between
the two, who=1's Air Defense Gun `1/2097` (21888, 19776) was finished (`active` false on 8663, true on 8695). It is 14
tiles from the wonder by `vector_dist` of the tiles, outside this crate's twelve.

**The search is cells, not tiles.** `ObjectsData::find_building@0065d260` at radius 0x900 takes its circle arm:
`(0x900 + 0x2ff) / 0x300` is 3, not above 9 (`65d2dd`–`65d300`). It walks the cells `circle_x/y[..circle_radius[3]]`
round the point's cell (`div_3_table[v >> 8]`, 768 units, `65d306`–`65d311`) and each cell's chain. Each object passes
vslots `0xc` and `0x4c` (`65d41f`, `65d42f`), then the type filter. Its distance is `vector_dist` of the two points'
tiles (`65d471`–`65d4b5`, `sar 6` through `div_3_table`) against 0x900. That is a bound in tiles, and inside three
cells it never binds. The wonder's cell is (26, 28) and the gun's (28, 25), offset (2, −3), `vector_dist` 3: on the
circle. `Sim::enemy_air_defense_near` now walks it through `buildings_on_chain`, as `find_enemy_combat_building`
does. The twelve-tile reading was the function's `SEAM` ("read and not run") and is gone.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 112 | units 63 (`2/63`, Biplane), 8696 | `orders.count`, `guys.length` | 0, 1 | 1, 17 | as theirs |
| 112 | units 34 … 127 (the base's other nine), 8696 | `orders.count`, `guys.length` | 0, 1 | 1, 17 | as theirs |
| 112 | builds 2025 (who=2's Airbase), 8697 | `inside_down` | 63 | 77 | as theirs |

The killer is `diff::held_eighteenth::tests::row_112_s_airbase_skips_a_wonder_an_air_defense_gun_three_cells_off_guards_on_run2236`.
It compares every units, builds, guys and world range on 8696 and 8697, and checks `2/63`'s one order on theirs. It is
red on the base ("units' ranges on 8696"). The mutation walking `circle_radius[2]` held (`tools/mutate.py`, `zsh
exited 101`, the same assertion). `print_ranges … run2236/map-14 8697 8773` finds 0 ranges differing over 8697 to
8771. Against run2210's sums the row's first parting moves **8696 → 8772** (units): units agreeing 8,696 → 8,887,
builds 8,697 → 8,903, ammo 8,698 → 8,896, deaths 8,711 → 8,899, groups 8,717 → 8,916, guys 8,697 → 8,892, leaders
8,701 → 8,890, cities 8,719 → 8,910, items 9,839 → 10,117, goods 8,998 → 9,962, world 8,697 → 8,897. Ours is no
longer over before the original's close (12864 → not over, `ENDS`' `(2210, 0, 0, −1, −1)`). Not whole.

**The next word**: on 8772 units record 75, who=4's unit slot 823 (type 242, at (29656, 68173)), `collide_o` ours 49
and theirs 56, alone; the same on 8773. run2236 holds it.

*Diff-backed*: the row, by run2236's 8696 to 8771. *Read, not diffed*: that the filter is the Air Defense Gun's ident
and not its lineage (`docs/GOLDEN.md` §50); the `SEARCH_ENEMY` predicate's direction (`is_enemy(owner, who)`, as it
stood).

### 34.2 Row 112 from 8772: a refused step names the wreck in its place on the chain (item 5123)

run2236 holds the word (§34.1). **The leaf is `Unit::detect_unit_collision@00617060`'s scan order.** `print_ranges …
run2236/map-14 8768 8772 --rec units:75`: 8768 to 8771 agree. On 8772 units range 20484, record 75 parts alone on
`collide_o`, ours 49 and theirs 56. `collide_who` (4) and `collide_frame` (8442) agree. The unit is who=4's A7V `4/75`
(TI 242, land), at (29656, 68173). It holds a move, an attack on `7/112` and a move. **The direction**: on 8772 both
sides' front move order holds `coll` (29666, 68156), 8771's proposed point. So both had a hard hit on tick 8771 at the
same point and stamped it. Theirs named `4/56`, ours `4/49`.

A probe (two commits, reverted whole) printed the scan on ours. Point (29666, 68156), hit unit cell (620, 1421),
`will_be_corner` 5, action ATTACK, overreach 85, world cell (38, 88). That cell's chain as ours walked it: 136, 135,
43 and 22, none on the hit cell; then 49, on it, `is_corner` 7, |5 − 7| ≠ 4, so hard. On 8770 ours walked the same
cell to its end and met **`4/56` last: a second A7V, dead, its disc kept** (`blocks_while_dead`).

The original's nine-cell loop walks one chain, `WData::get_down` and each object's `+0x2c`/`+0x2e`, and records the
first hard candidate. A blocking wreck stays on that chain until `DeathObj::clear_blocking`, **at the place it held
when it died** (`docs/COLLISION.md` §3.2). This crate holds that whole chain (`object_heads`, item 4098). But the scan
walked the units' chain and then the death list's wrecks (item 3233, `docs/GOLDEN.md` §131), so a wreck always came
last. In theirs `4/56` stands above `4/49` and is named first. **Built**: `SimDetect` walks `object_heads` and
`chain.below` (`chain_from`). A live unit is a node; a dead one that passes item 3233's wreck filters is a wreck node;
a building is passed over. That last is a SEAM: the original asks a building's vslots too, and the scan met no
building before this change either.

| row | record, state | field | ours before | theirs | ours now |
|---|---|---|---|---|---|
| 112 | units 75 (`4/75`, A7V), 8772 | `collide_o` | 49 | 56 | 56 |

The killer is `diff::held_eighteenth::tests::row_112_s_a7v_names_the_wreck_above_its_neighbour_on_the_whole_chain_on_run2236`:
every units, builds, guys and world range on 8771 and 8772, then the three by name. It is red on the base, on "units
range 20484 on 8772" (49 against 56). The mutation that hands a live unit further down the chain ahead of a wreck held
(`tools/mutate.py`, `zsh exited 101`). It went red earlier, on 8771's units range count (44,800 against 46,639): the
wreck's place already orders earlier steps in this row. Against run2210's sums the row's first parting moves **8772 →
8890** (units, leaders): units agreeing 8,887 → 8,890; the other lines as they stood. Not whole.

**The next word**: `print_ranges … 8886 8891` agrees through 8889. On 8890 units record 122 parts: who=5's slot 1795,
type 281, at (60360, 38732). `damage` is ours 69, theirs 81; `damage_o` 74 and 130; `damage_frame` 8837 and 8889.
Leaders records 2 and 5 part at bytes 2644 (0x17 and 0x18) and 2646 (0x15 and 0x16). Theirs struck `5/122` on 8889 and
ours did not. On 8891 who=2's slots 2453 and 2461 (type 269) take `order.target` `ox` 196 ours, 122 theirs. run2236
holds it.

*Diff-backed*: the wreck's place in the scan, by run2236's 8771 to 8889. *Read, not diffed*: a building met by the
scan (`docs/COLLISION.md` §3.2, "Not established").

### 34.3 Row 112 from 8890: a decoy's round strikes in theirs (item 5125, first act)

**The record.** `print_ranges … run2236/map-14 8886 8890 --rec units:122`: 8886 to 8889 agree. On 8890 who=5's
`5/122` (TI 281, the Anti-Aircraft Gun, land) parts on `damage` (ours 69, theirs 81), `damage_frame` (8837, 8889)
and `damage_o` (74, 130). `damage_who` is 2 on both sides. The striker is who=2's `2/130`, a decoy Light Tank
(TI 239, land). Its `unit_masks` reads 0x51005 (bit 0 set) on both sides, its `o_up` is −1, and its order is an
attack on `5/122` (uid 325). Its record agrees on both sides through 8890.

**The direction: theirs acted.** `--rec ammo:13` agrees on 8888 and 8889 and lands on 8889: `owner` 2, `o` 130,
`whom` 5, `ox` 122, `cur_time` 5 of 6, landing (60364, 38485). A probe (`RON_PROBE_5125`, `bbf53943b`,
`e22461354`, reverted whole) shows ours' round reach `do_damage_round` with `hit_target` true. Ours then returns at
the decoy head before `get_damage`, `note_blow` and the overkill record. Theirs dealt 12 and counted the blow
(leaders bytes 2644 and 2646, each +1). The 8889 blow is not theirs' first by this decoy: on 8852 slot 10
(`owner` 2, `o` 130, the same target) lands and both sides refuse it, the states agreeing on 8853. Between the
two frames `2/130`'s dumped record changes only `mana_burn` (29 → 66), `recharging` and the turret.

**Not established.** Why `Object::do_damage@0064a480`'s head passes on 8889. The listing (`64a4b4`..`64a4dc`)
tests `units[this->who][this->o] + 0x68 & 1` after vslot `+0x18` (the folded `return 1`), and `this` is
`objects[+0x3c][+0x40]`. The only decompiled writers of bit 0 are `SpellType::cast_create_decoy@00674370` (`|= 1`)
and `Group::action_unitmask@006fcb90` (sets or clears `param_1`). The next act is a packet at
`RON_STATE_FRAME=8888`, hooked at `64a4d8` on the slot 13 landing. It reads `eax`, `[eax+0x68]` and `objects[2][130]`,
which tells whether the bit reads 0 there or the pointer is not `2/130`'s.

### 34.4 Row 112 from 8890: a bribed decoy's closed slot is no decoy (item 5127)

**The packet.** run2266 (`docs/RUNS.md`) at logger frame 8889, the blow's own tick (`damage_frame` 8889; a packet
at logger frame N runs tick N, so 34.3's 8888 would have left two ticks). On it `units[2][130]` and
`objects[2][130]` are one object, `unit_masks` 0x51005. `Objects::inc_time` alone refuses the round at
`do_damage`'s head (`64a4dc`). The whole tick (`process_all`, then `inc_time`; the TEB's TLS pointer poked back,
`docs/RUNS.md`) strikes: `Unit::close+0xbe5` (`0060fa35`) writes `2/130`'s `unit_masks` 0x51005 → 0x51004 inside
`process_all`, through `Unit::swap_team+0x762`, which `SpellType::cast_bribe+0x385` calls with who=5. Then
`do_damage+0x197` stamps `5/122`'s `damage_frame` 8889.

**The direction and the rule.** Both sides bribe `2/130` on 8889 (its record and the copy's agree). The predicate the
head reads is the shooter slot's own bit 0, and `Unit::close`'s last statement clears it on every path, the bribe's
included (COMBAT §7.1). Ours' `Sim::unit_swap_team` (`crates/sim/src/spells/bribe.rs`) closed the old squad without
`clear_decoy_at_close`, which every other close path calls, so the closed `2/130` still read as a decoy and its round
in flight struck nothing. It now clears it. The new unit keeps bit 0 on both sides (`swap_team` copies every mask
but `0x40000`), so the bribed decoy stays a decoy under who=5.

**The value diff.** On 8890, units record 122 (`5/122`): `damage` ours 69 → 81, theirs 81; `damage_frame` 8837 →
8889; `damage_o` 74 → 130. Leaders 2 and 5, bytes 2644 and 2646 (the blow's counters): 0x17 → 0x18 and 0x15 → 0x16,
theirs'.

**The score.** Row 112 (run2210, 13,014 states): **whole**, all twelve lines 13,014 of 13,014 (units and leaders
8,890, builds 8,903, ammo 8,896, deaths 8,899, groups 8,916, guys 8,892, cities 8,910, items 10,117, goods 9,962,
world 8,897 → 13,014). The first parting 8890 → none. `EIGHTEENTH_LINE` (5, 8) → (6, 8)
on the merged tree (item 5114 took row 12 whole beside it). Rows 92 and 132 did not
move.

**Tests.** `diff::held_eighteenth::tests::row_112_s_bribed_decoy_s_round_strikes_5_122_on_run2236` (rondata): every
units and leaders range on 8889 and 8890 against run2236's, the closed `2/130` no decoy, and `5/122`'s
`(damage_frame, damage_o, damage_who)` (8889, 130, 2). Red on the base on units range 27623 (record 122, `damage`
69 against 81); `tools/mutate.py` dropping the new `clear_decoy_at_close` turns it red the same way (`zsh exited
101`). The pin is `EIGHTEENTH_SCORES[5].moved`.

**What is not established.** Which of who=5's units cast the bribe, and why on 8889: both sides agree, so it was not
read.

## 35. Parity held out, eighteenth: row 132 from 1134 (item 5113)

**The word.** Row 132 (run2211's sums: East Indies, age 8, the Huge map, eight seats in four teams of two; 11,846
states, closed on 11845) parted first on leaders on 1134. Run2221's ranges (1130 to 1384), through `print_ranges …
1130 1135 --rec leaders:5` and `--rec leaders:7`, give the value diff:

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 1133 | leaders 5 and 7 | `new_rares` | `[42, 41, 66]` | `[42, 41, 66]` |
| 1134 | leaders 5 and 7 | `new_rares` | `[42, 41, 66, 49, 62, 67]` | `[42, 41, 66, 62, 67, 49]` |

The same three goods-list indices, appended in another order, standing to 1140 with nothing else parted. Records 5
and 7 are one team's, and both lists take the same order because `Leader::new_rare@006d9e70` pushes a good onto the
finder's list and every ally's in one call. So the order is the order of the calls, not of the team's seats.

**The direction.** Both sides acted on 1133: `frame % 100 == 0x21`, `GameDaemon::update_all_seen@00732840` clears
`seen` and re-sweeps every object, and each sweep's `reveal_fog` meets the rare under a newly lit cell. In ours
(a probe on `Sim::new_rare`, reverted whole), the unit loop met good 49 (type 11, cell (49, 18)) from seat 6's and
seat 7's units, and then goods 62 (type 32, (81, 12)) and 67 (type 36, (80, 4)) from seat 5's. Theirs met seat 5's
two first.

**The rule.** `update_all_seen`'s two loops are each by seat, then by object number. The building loop walks
leader by leader, and within a leader `ObjectsData::lists[who]` over `2000..build_mark[who]` and then
`3000..wall_mark[who]` (`obj_mark[1]`, `obj_mark[2]`). The unit loop then walks leader by leader over
`0..unit_mark[who]` (`ObjectsData +0x15c`). Ours walked `Sim::buildings` and `Sim::units` in creation order.
`Sim::update_all_seen` (`crates/sim/src/vision.rs`) now sorts the buildings by `(owner, wall, index)` and the units
by `(owner, index)`. The building order is not `Objects::process_all`'s `(wall, owner, index)` (frame.rs): there the
walls follow every leader's buildings, and here each leader's walls follow its own buildings.

**The score.** Row 132 (run2211, 11,846 states): leaders 1,775 → 3,465, and the first parting 1134 → 3109, on builds
(builds 3,109, units 3,465 unchanged). Rows 92 and 112 did not move. `print_ranges` over run2221's whole window
(1130 to 1384) reads 0 ranges.

**Tests.** `update_all_seen_meets_rares_by_seat_then_object_number` (sim, `economy/rares/tests.rs`): three
deployed boats of two allied seats are created as seat 1's object 14, seat 1's object 3, and seat 0's object 7,
each over its own rare. The resync gives both lists `[seat 0's, seat 1's object 3, seat 1's object 14]`.
`tools/mutate.py`, dropping the unit sort, turns it red with the creation order `[0, 1, 2]` (exit 101). The pin is
`EIGHTEENTH_SCORES[6].moved`, held by `the_eighteenth_held_out_games_score_as_pinned_rows_112_and_132`.

**What is not established.**
- The building loop's order is built from the listing, and no test or walk holds it. Its first loop's vslots
  (`+0xc`, `+0x4c`, `+0x10`, `+0x2c`) are the arms item 1446 ported, unchanged here.
- The original's unit loop runs over eight seats (`0x15c..0x17c`). Ours sorts every owner and leaves seats 8 and 9
  to `update_seen`'s own `who >= 8` refusal. The two agree while no unit of those seats lights fog.
- ~~Row 132's next word, builds on 3109, is past run2221's ranges (1384), and nothing on disk reaches it.~~ Read off the
  sums alone and closed by §35.1 (item 5118).

### 35.1 Row 132 from 3109: a rival with Computerization has seen a building on its land (item 5118)

**The word.** Row 132 (run2211's sums) parted first on builds on 3109: ours 1830627663, theirs 1491151215, the line
145,474 bytes long in both. Run2221's ranges stop at 1384, so the leaf was read off the sums. `tools/adler_solve.py
… builds 3109` fits one byte twice, each +32: record 2044's `job_counter..demolition[26]` 202 → 234, and record 2010's
`who..y_internal[9]` 6 → 38. The second is byte 2 of a standing building's masked `x`, a move of `0x200000`, and it
leaves the fits by 3112. The first holds on 3110 and 3112. Byte 26 of the `WallData` range is `+0x62`, `ever_seen`.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 3109 to 3112 | builds `1/2044` (seat 1's city, type 414, under construction) | `ever_seen` | 202 (seats 1, 3, 6, 7) | 234 (and seat 5) |

On 3109 ours prints the same record's `flags` 35 → 51 (`damage_marked`) and `construct_hits` 14 → 18. That is the
building's eight-point bleed on a rival's land, which ours already makes. So the city stands on seat 5's ground on
both sides.

**The direction.** Theirs wrote seat 5's bit and ours did not. `ever_seen` has four writers in the export:
`Wall::check_ever_seen@0063ce70` (the scan of the current sight over the footprint, ported), two arms of
`Wall::process@00640450` (`:230`–`:233` and `:266`–`:269`, one for each side of the rush-rules branch), and
`Build::process@0061edf0:574` (a leader targeting the city under `team_style == 2`). The `Wall::process` arm runs on
`(frame + o) % 32 == 0`, and `3108 + 2044 = 5152 = 161 × 32`: the hook frame our state 3109 pairs with.

**The rule.** `Wall::process` takes the land's owner (the cell under the building, or for a dock
`check_enemy_adjacent`'s ring) through three refusals: below 0, the owner's own, an ally. Before the started test
that disbands a site or bleeds a building, it then reads that owner's `leader_flags & 0x2000`. That bit is
Computerization's territory reveal (`holds_bonus(…, territory_reveal_preq)`; the leaders line's own bit,
`checksum/leaders.rs`). When it is set and the owner's bit is not yet in `ever_seen`, the arm ors it in and calls
`check_ever_seen(this, 1)`. Ours carried the bleed and dropped this arm. `Sim::enemy_land_owner`
(`combat/fight/stats.rs`) now returns the rival that `bleeds_in_enemy_land` refused on.
`Sim::enemy_land_revealed` (`vision.rs`) sets the bit and calls `check_ever_seen(b, true)`. `Sim::process_building`
(`cities/city.rs`) asks it in place of `bleeds_in_enemy_land`, ahead of the disband and the bleed.

**The score.** Row 132 (run2211, 11,846 states): builds 3,109 → 3,464; the first parting 3109 → 3153, on builds
(units 3,465 unchanged). Rows 92 and 112 did not move. `EIGHTEENTH_SCORES[6].moved`, re-pinned by
`repin_held.py --row 132 --write`.

**Tests.** `a_building_on_a_computerized_rival_s_ground_is_ever_seen_by_it` (sim, `cities_tests.rs`), written red
first on the base (`left: 0, right: 2` at the bonus's step): a finished barracks on seat 1's land bleeds 8 on its
32-frame step without the bit. Off the step, with Computerization held, nothing is written. On the next step the
bit is set and the bleed still lands.

**What is not established.**
- The rush-rules branch (`:266`, every 16 frames while war is not allowed) is not modelled, as
  `ENEMY_TERRITORY_PERIOD` already says. The arm rides the 32-frame step alone.
- `Build::process`'s `team_style == 2` writer (`:574`) is not ported. No row of the eighteenth plays that style.
- The arm's forced `check_ever_seen` returns early in ours when the world has no fog (`has_fog`), and the original
  has no such gate. The bit is set either way; on a fogless map ours skips the meet loop.
- Row 132's next word, builds on 3153 (ours 3410455255, theirs 639068951), is past run2221's ranges. The solve fits
  record 2028's `job_counter..demolition[25]` 16 → 80, the high byte of `build_masks`, on ~~seat 7's city `7/2028`:
  ours 0x1000 (`activated`), theirs 0x5000~~ seat 5's city `5/2028`, ours 0x1030, theirs 0x5030 (§35.2), with `eject_pending` (0x4000) set. It also fits record 2020's `type[1]`
  1 → 65, a type moved by `0x4000`. Both are candidates.

### 35.2 Row 132 from 3153: seat 5's struck city defers an ejection in theirs (item 5122, a first act)

**The word.** Row 132 (run2211's sums) parts first on builds on 3153: ours 3410455255, theirs 639068951, the line
145,980 bytes on both sides, `Δa` 64, `Δb` 23233. `tools/adler_solve.py … builds 3153` fits two single bytes, both
`+0x4000` on a short: record 2020's `type[1]` 1 → 65 (range 2965), and record 2028's `job_counter..demolition[25]`
16 → 80 (range 8939), the high byte of `build_masks` (`WallData +0x61`). The line is longer than twice Adler's modulus,
so each byte value has two or three places that fit, and a fit is a candidate (item 4953). No record is new, gone or
resized against 3152, and 92 change on ours' side.

**The print** (`print_ranges … run2246/map-18 3149 3153`; the set starts on 3150). 3150 to 3152 agree on every line.
On 3153 one range parts: builds range 8939, record 2028, `build_masks`, ours 4144 (`0x1030`), theirs 20528
(`0x5030`). The `type` fit was noise.

**Whose city** (a probe in the solve walk, reverted whole). Every seat holds an `o` 2028, a city. On 3153 only seat
5's, `5/2028` (`b174`, hits 5304, at (66048, 26112)), holds `under_attack` 3 (`0x30`): it takes 2 damage on 3152 and
is marked. Seat 7's (`b215`) reads `0x1000`. So the record is seat 5's, not seat 7's as §35.1 read it. **And it
is seat 5's Shipyard (`TypeIndex` 434), not a city** (item 5128's packet, §35.4): every reading below that calls it
the city is of the wrong type.

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 3153 | builds `5/2028` (seat 5's city, struck on 3152, damage 0 → 2) | `build_masks` | `0x1030` | `0x5030` (`eject_pending`) |

**The writers of a building's `0x4000`** (the export, every `| 0x4000` near `+0x60`):

- `Build::check_capture@006276a0`, its `else` arm: eligible (`BuildData::check_capture_eligible@0062d1d0`) and
  `inside_down` (`+0x28`) not negative. Ours' city is level 0 and empty, so neither input holds. Of its four callers,
  `Build::process@0061edf0:643` runs on `(frame + o) % 64 == 0`, and 3152 + 2028 is 60 mod 64. `Object::do_damage`,
  `Object::valid_target` and `Group::action_attack` each need the city to be eligible first.
- `Object::eject_contents@0064cd20`, `param_2 < 0` on a building that cannot carry air. It never reads the garrison.
  Its callers on a building: `Object::take_damage@00652020:290` (damage at `hits(0)`, ported; the city's damage is 2
  of 5304); `Wall::update_hits@0063f0d0:198` and `Object::close@00647160:24` (each needs a garrison);
  `Build::swap_team@00628210` (a capture); `Leader::blow_up_units` (a defeat, from `Leader::defeat_by`);
  `Group::action_eject_all@00710b40` (`num_inside > 0`); `Group::action_alarm@0070ec30` (`param_2` 0x32, the
  undeferred arm); `Object::do_damage@0064a480:953` (the Flamethrower's, ported in `combat::fight::flame`) and
  `:1136`–`:1154` (the target type's vslot `+0x108`, `is_dock`, struck by the Fire Raft line or an air attacker; not
  ported; parked as 5122b). `Unit::set_new_location@005f8d20:104` ejects a boat, which is no building.
- `Build::activate@00623e20:529` and `BuildType::mask_me@006312a0:96` write `0x4000` to a `CityData` word and a
  world cell. `SpellType::cast_ambush@00671610:52` writes `leader_flags`. None of the three is `build_masks`.

**The direction.** Theirs set `0x4000` on hook frame 3152 and ours did not. The city is struck that frame on both
sides, not killed, at level 0 with damage 2 of 5304. Of the writers above, a hit with no ceiling reached and no capture
leaves `do_damage@0064a480:953`, the Flamethrower's arm, which sets the bit whatever the garrison holds. Ours carries
that arm (`Sim::flame_garrison`), so the question is the attacker: who struck `5/2028` on 3152, and why ours' arm
refuses it. Not read.

**The take.** Run2246, row 132's file with every line's ranges from 3149 (`RNG_FROM`) to the original's close on
11845, through `pass_takes.sh` (`docs/RUNS.md`).

**What is not established.**
- ~~The attacker of `5/2028` on 3152, and whether `:953`'s arm is the writer.~~ The Mig `1/117`'s crash round, and
  `:953` is not the writer (§35.3).
- `BuildData::check_capture_eligible` asks `level > 5` of a city centre (`flags & 0x20`) and `level > 4` of anything
  else. Ours' `Sim::capture_eligible` asks `> 5` of every building. Not reached on row 132; parked as 5122a.

### 35.3 Row 132 from 3153: a dead Mig's crash strikes the city, and no writer the export holds fits (item 5124)

**The blow** (`RON_DEBUG_AMMO=3133-3153` and `RON_DEBUG_UNIT=1/117@3125-3140` on our walk of row 132, no capture).
who=1's Mig `1/117` (`TY` 249, `TI` 299, `MIG`, air) dies on 3134 to `5/96`'s round. On 3135 its crash round (slot
4, target none, launched from (64087, 26083, 1756), 18 frames) is in flight. It drifts on its bank and comes down on 3152
at (66156, 25363), inside seat 5's Small City `5/2028` (66048, 26112). `Ammo::do_damage@00678060`'s ground arm
finds the city there and calls `Object::do_damage` on `objects[+0x3c][+0x40]`, the shooter's slot, whatever its state.
The city takes 2 of 5,304. No other round lands near the city on 3152. The only Flamethrowers in reach are seat 5's own
(`5/100`, `5/107`, `5/125`, `5/170`).

| state | record | field | ours | theirs |
|---|---|---|---|---|
| 3152 | ammo, the crash round (slot 4) | shooter `owner`/`o` | 1/117 | 1/117 (the ammo line agrees on run2246) |
| 3153 | builds `5/2028` | `damage`, `construct_hits` | 2, 5,304 | 2, 5,304 (the range agrees) |
| 3153 | builds `5/2028` | `build_masks` | `0x1030` | `0x5030` |

**The attacker is no Flamethrower, so `:953` is not the writer.** The listing at `64bc17`–`64bc3d` asks `is(0x83, 0)`
(`FLAMETHROWER`) of `%edi`, the attacker, before it reads the target. The Mig is `0x12b`.

**And no writer the export holds fits on the reading.** Every `| 0x4000` on a `+0x60` short and every store to
`build_masks` or its `+0x61` byte, by name and by address (12 `call 0x64cd20` sites in the listing, every one named):

- `do_damage:1136` reads the target type's slot `+0x108`. The PE resolves it on both of `BuildType`'s `Type` vtables
  (`b42b94`, `b428d4`) to `BuildTypeData::is_dock@00472a70`, `is(0x1b0)`. A Small City (0x19e) is no dock.
- `take_damage:288` and `Wall::update_hits:198` compare `damage` with `hits(0)`. `BuildData::hits@0062e740` reads
  `+0x54`, `construct_hits`, which is 5,304, and the latter also needs a garrison.
- `check_capture:363` needs `check_capture_eligible@0062d1d0`: `health_level` (`Build` slot `0x118`,
  `ObjectData::health_level`) above 5 or 4. Damage 2 of 5,304 is level 0.
- `Group::action_alarm` passes `param_2` 0x32, the undeferred arm. `Group::action_buildmask` passes only what
  `WallData::valid_buildmask@0063e2a0` admits, `0x40` or `0x80`. `Unit::think_carry`, `think_carry_military` and
  `set_new_location` eject a unit. `Object::close`, `action_eject_all`, `swap_team` and `blow_up_units` need a
  garrison, a capture or a defeat.
- `Build::process:562` and `City::init:52` write a `City`'s `+0x61`, not a `WallData`'s.

So the premise has a hole: an input this reading takes as agreeing does not agree, or a writer this grep misses
exists. Its next step is a packet, not a further reading.

**The assertion.** `row_132_s_city_5_2028_is_struck_by_the_mig_1_117_s_crash_on_3152` (rondata, `held_eighteenth`;
renamed by item 5128 to `row_132_s_shipyard_5_2028_defers_its_ejection_under_the_mig_1_117_s_crash_on_3152`):
the round's shooter is the dead `1/117` with `TI` 299, the city is whole on 3152, and it reads damage 2 and
`construct_hits` 5,304 on 3153.

**What is not established.**
- ~~Which function writes theirs' `0x4000` on hook frame 3152. A packet at `RON_STATE_FRAME=3151`, with `step4.py
  --watch` on `5/2028`'s `+0x60` over `Objects::process_all`, names it.~~ `do_damage:1136`'s dock arm: `5/2028` is a
  Shipyard, not a city, so `is_dock` holds (§35.4).
- ~~Whether theirs' Mig record at `objects[1][117]` still reads `MIG` on 3152.~~ It does: the packet's hook at
  `64c0dd` reads the attacker's `TypeIndex` `0x12b` (§35.4).

## 35.4 Row 132 from 3465: a dock struck from the air defers its ejection (item 5128)

**The packet** (run2268, logger frame 3152, `docs/RUNS.md`). The state first parts on 3153, so the tick that writes
it is trace tick 3152 and the packet is logger frame 3152 (`docs/EMULATOR.md` §8), not the 3151 the booking named.
`unitaddr.py` at (66048, 26112) finds one object, who 5, `o` 2028, `build_masks` `0x1000`. Its type data (`+0x18`)
is `TypeIndex` 434, **`SHIPYARD`**, `is_list` DOCK, ANCHORAGE, SHIPYARD. §35.2 and §35.3 read it as a Small City.

**The writer.** `step4.py --entry 65dce0 --then 65db70 --watch 0x15125e5c+0x60:2` over tick 3152 records four
writes: `Wall::process` twice (`0x1000`), `Object::take_damage+0x4c9` (`0x1030`, the blow's `under_attack`), and
`Object::eject_contents+0x8a` (`0x5030`). The last is `eject_contents(1, -1, 0, 1)` called from
`do_damage+0x1c8c`, the `:1136`–`:1154` arm §35.3 ruled out on the city's type. Hooks: vtable `b42b94`'s slot
`+0x108` (`BuildTypeData::is_dock@00472a70`, the PE) answers 1 on the Shipyard's type, and the attacker's
`TypeIndex` is `0x12b`, the Mig, so the arm's air test (`domain`, `+0x218` == 2) decides it. The rule is
`docs/COMBAT.md` §7.5.

| state | record | field | ours (base) | ours (5128) | theirs |
|---|---|---|---|---|---|
| 3153 | builds `5/2028` (seat 5's Shipyard, struck by `1/117`'s crash round on 3152) | `build_masks` | `0x1030` | `0x5030` | `0x5030` |

**The build.** `Sim::dock_struck_from_the_air` (`crates/sim/src/combat/fight/dock.rs`), called from `deliver` on a
Build-proper hit that did not kill, after `sunkawakan_pay` and ahead of the capture check. Red first:
`row_132_s_shipyard_5_2028_defers_its_ejection_under_the_mig_1_117_s_crash_on_3152` failed on its last assertion
(`eject_pending` on 3153) on the base. A mutation through `tools/mutate.py` that drops the air test turns it red
(`mutation: held`).

**The score.** Row 132's builds line agreed 3,464 of 11,846 states, parting on 3153 alone. With the arm it agrees
3,465. The row's first parting moves **3153 → 3465**, where units, builds, ammo, guys and world part together
(`EIGHTEENTH_SCORES[6].moved`, re-pinned by `repin_held.py`).

**What is not established.**
- The Fire Raft and Heavy Fire Raft arm: no capture shows it.
- ~~Row 132's parting on 3465: not read.~~ Read: §35.5.

### 35.5 Row 132 on 3465: a Citizen leaves an Oil Platform aboard a new Freighter (item 5130)

**The print** (`print_ranges … run2246/map-18 3461 3465`; 3461 to 3464 agree on every line). On 3465 the original
holds one unit more: who=6's `6/247`, uid 321, `TypeIndex` 322 (`TRANSPORTFREIGHTER`, sea), at (34200, 8136),
`damage` 118, `inside_down` 36. Units range 31463 onward: ours' record there is the next unit, who=7's `7/0`, so every
later units and guys record shifts by one, and the rest of the units, guys, builds, ammo, world and leaders rows on 3465
follow from that one birth. The cast, by `TypeIndex` (the dump's `type` is `type_index`):

| object | type | 3464, both sides | 3465, ours | 3465, original |
|---|---|---|---|---|
| `6/36` | 50 `PEASANTS`, land; `damage` 78 of 85 | `inside_up` 2031, `down_who` 0 | unchanged | `inside_up` 247, `down_who` 6 |
| `6/2031` | 422 `OILPLATFORM`, (34176, 7296), whole | `inside_down` 36, `up_who` −1 | unchanged | `inside_down` −1, `up_who` 6 |
| `6/247` | 322 `TRANSPORTFREIGHTER` | absent | absent | born, `inside_down` 36, `damage` 118 |

Leader 6's `flags` gains `0x800000` (`Unit::init`'s score bit) and four bytes at 2592 read `0xff`: effects of the
birth. Over 3466 to 3471 the Freighter sails from (34200, 8136) to (34124, 8208) with the Citizen aboard.

**The draws** (`report.py … run2246 rontrace.log draws 3464`): 2 of the tick's draws are `Guy::init_real+0x52 <
Unit::init+0xb97 < Objects::init_unit+0xbd` (indices 74 and 75, seeds `47a3570b` and `747bc0ee`), between a run of
`Unit::do_move` set-anim draws (66 to 73) and the `inc_time` draws (76 on): the birth sits in `Objects::process_all`,
after the units that moved.

**The original's arm** (`Unit::come_out@00617c10`, `617e35`–`617fb5`, the listing): a unit inside a container whose
type `is(0x1a6, 0)` (`OILPLATFORM`, vslot `+0xb8`, the lineage test `+0x60`), and whose own type's `+0x218` is 0,
does not walk out. It takes `LeaderData::current_upgrade(who, TRANSPORTBARGE 0x140)` (the barge itself when that is
negative) and `Objects::init_unit(who, it, platform x, platform y, −1, −1, −1)`; on a refusal it returns 1. Then
`Unit::same_damage@005f9400(boat, o, who)`, `Object::insert_inside@00647e90(boat, o, who)` (the boat goes to the
bottom of the unit's chain, inside the platform), and `come_out(boat, 0)`. `come_out` returns **0 on success**: then
`Object::remove_from_inside@006480f0(unit)` and `insert_inside(unit, boat, who)` put the unit aboard, and the call
returns 0. On a refusal (1) the boat takes `Unit::die@0060eda0` (vslot `+0x158`, the direct call
`Object::die@00647080(0, −1, 0)`), and the call returns 1. This crate's [`Sim::come_out`] carries no such arm: from an
Oil Platform it sweeps the land ring and refuses. The `damage` 118 is `same_damage`'s 78 of 85 carried onto the
Freighter's hits.

**Not the caller.** `Unit::process@00610bc0:561`'s inside arm runs on `(who + frame) & 31 == 0` (14 here);
`Build::process_ejection@006201e0` needs `build_masks & 0x4000` (`6/2031` reads `0x3000`); `Wall::process`'s oil
platform arm runs on `(frame + o) & 0x7f == 0` (119 here); `Leader::eject_my_shit_from_his_ass@006d0220` has the one
caller `Leader::set_diplo`. Still open: `Group::action_eject_all@00710b40` (from `Unit::move_step` and
`Unit::think_carry_civilian`), `Object::eject_contents` (from `think_carry`, `think_carry_military`,
`set_new_location`, `take_damage`), `Unit::do_cast` and `CommandPackage::process`.

**The packet** (run2272, logger frame 3464, `docs/RUNS.md`). The emulated tick stops in `PathFinder::find_upath`
before the watched `inside_up` is written; the caller is the next lane's first act.

**What is not established.**
- ~~Which caller asks the Citizen's `come_out` on 3464, and so why ours does not.~~ `Group::action_alarm`'s
  `eject_contents(0, PEASANTS, 0, 0)`, which ours reaches too; ours refused at the arm (§35.6).
- What the unit type's `+0x218` is (zero for a Citizen, non-zero for a boat, by the arm's use).
- ~~`come_out(boat, 0)`'s spot for a Freighter leaving a platform: (34200, 8136) is the platform's point plus
  (24, 840).~~ The boat's own `come_out` sweeps the sea ring round the platform and finds it (§35.6).

### 35.6 Row 132 from 3465: a Citizen leaves an Oil Platform aboard a new Freighter, built (item 5132)

**The caller, ours' side.** On tick 3464 ours' `Group::action_alarm` reaches who=6's Oil Platform `6/2031` as
theirs does (run2272's packet, DECISIONS 180 §4): [`Sim::eject_citizens_now`] is `eject_contents(0, PEASANTS, 0,
0)`, and it asked `come_out(6/36)`. Ours' [`Sim::come_out`] then answered `host_is(0x1a6)` no for a land unit and swept
the land ring round a platform at sea, which refused; `come_out` failing ends the walk, so `6/36` stayed inside.
Nothing upstream of the arm was missing.

**The arm, built** (`Unit::come_out@00617c10`, `617e35`–`617fb5`, the decompile and §35.5's listing read). The
view's `host_is(0x1a6)` now answers by lineage for every unit, and its `barge` leaf births
`current_upgrade(who, TRANSPORTBARGE)` (the barge itself when that is negative) on the platform's point through
[`Sim::transport_boat`], `Objects::init_unit`'s port. [`Sim::come_out_by_barge`] runs the rest in the listing's
order: `same_damage(boat, unit)`; `insert_inside(boat, unit)`, which hangs the boat under the unit, so the boat's
`get_inside` (`ObjectData::get_inside@00651a80` climbs unit hosts to the first building) is the platform; and
`come_out(boat, 0)`, the sea arm round the platform. On 0, `remove_from_inside(unit)` and `insert_inside(unit,
boat)` put the unit aboard. On 1, the boat takes `die(0, −1, 0)` and the unit stays.

**The value diff** (run2246, 3465). Ours on the base: no `6/247`; `6/36` `inside_up` 2031; `6/2031` `inside_down` 36.
Ours built, as theirs: `6/247`, TI 322 (`TRANSPORTFREIGHTER`), at (34200, 8136), `damage` 118 (`same_damage` of the
Citizen's 78 of 85); `6/36` aboard it; `6/2031` empty.

**The chain's stale words.** With the arm alone, units still parted on 3465 by two words: `6/36`'s `down_who` (range
23478) ours 0, theirs 6, and the Citizen `6/135`'s `up_who` (range 26233), at (31512, 8616), ours 4, theirs 6.
`remove_from_inside@006480f0` ends in `add_to_world`, on the point the unit went in at, (32254, 9080), so `6/36`
heads that cell's chain for a moment over `6/135`; `insert_inside` then opens on `remove_from_world`, and both words
stay stale, the same splice [`Sim::boat_dies_into`] leaves (item 4530). Built as `chain_add` then `chain_remove` on
the unit. `print_ranges … run2246/map-18 3464 3470` reads 0 ranges.

**The score.** Row 132 (run2211, 11,846 states): units 3,465 → 4,327, and the first parting 3465 → 3831, on ammo.
Every line moves: builds 4,351, ammo 4,213, deaths 4,345, groups 4,338, guys 4,328, leaders 4,348, cities 4,364,
items 5,521, goods 4,767, world 4,331; ours' game ends on 11773. `repin_held.py --row 132 --write`.

**Tests.** `row_132_s_citizen_6_36_leaves_the_oil_platform_aboard_a_new_freighter_on_3464` (rondata,
`held_eighteenth`): red on the base at "6/247 born on 3464", green built. `tools/mutate.py`: `host_is(0x1a6)` answering no for a land unit (the base's rule) holds at "6/247
born on 3464"; dropping the `chain_add` holds at the chain words, `(0, 4)` against `(6, 6)`.

**The next word.** Ammo on 3831, record 64: the round's `launch_x` ours 51208, theirs 51207, and its spline after
it (`print_ranges … run2246/map-18 3829 3831`).

**What is not established.**
- A squad (`uber_size > 1`) leaving a platform this way: the listing moves `this` aboard alone, and what becomes of
  its `o_down` figures is not read; row 132's Citizen is one figure (the SEAM on [`Sim::come_out_by_barge`]).
- The refusal arm (no free unit slot, or no spot on the sea ring) is built from the listing and walked by no capture.

### 35.7 Row 132 from 3831: the Missile Cruiser's launch cell lands on the float (item 5142)

**The round and its owner** (run2246's ranges, 3827 to 3831, no take). Ammo record 64 is born on 3831 (`cur_time`
1): `owner` 4, `o` 140, at `5/78`, `gpiece` 60192, `traj` 2. Its shooter `4/140` is `TypeIndex` 330, the Missile
Cruiser (sea; piece 280), and agrees on both sides on 3830 and 3831: the figure at (51021, 21203), `angle` 370933760,
`turret_angles[2]` and `[3]` 846200832, `cur_anim` 10 at `cur_time` 14. Frame 14 of anim 10 releases launch cells 2
and 3 (the aft turrets, item 3849's [`pivot::RELEASES`] rows), records 61 and 64. Record 61 agrees.

**The rounding at its facing.** [`pivot::release_rotation`] of the hull reads 211 and [`pivot::fast_degrees`] of
the turret 70. At cell `(211, 70)` the exact integer form of node 3 gives (187, −316); theirs is (186, −316), as
`launch_x` 51207 = 51021 + 186 says. Every other word of the record (`dx`, `control_verts`, the spline) follows from
that one unit. Piece 280's twelve [`Release::float_lands`] lists were empty, never measured (parked 3849c).

**The measurement.** `get_position.py … pivot 280 <node> <anim> <time> 4` on run1484's packet (item 3849's), the
twelve rows, 92,416 cells each: **92 of 1,108,992 cells** disagree with the exact form, and `(211, 70, 186, −316)`
is node 3's. `CHAR_ATTACK2`'s lists are anim 10's, whose entries are the same bits. Written into `pivot.rs`; the
sweeps are `~/ron-data/lab-experiments/2026-12-09-item-5142/sweeps/`, outside git.

**The value diff** (run2246, 3831). Ammo record 64: `launch_x` ours 51208 → 51207, theirs 51207; `dx` 1116905461 →
1116916721, theirs 1116916721; `control_verts[0]` and `[1]`, `spline.type..depth` and the spline's verts and normals
with them. `print_ranges … run2246/map-18 3827 3840` reads 0 ranges.

**The score.** Row 132 (run2211, 11,846 states): ammo 4,213 → 4,337, units 4,327 → 4,328, leaders 4,348 → 4,349;
the first parting 3831 → 4328 (units, guys, world). `repin_held.py --row 132 --write`.

**Tests.** `the_original_s_release_agrees_on_every_cell_for_piece_280` (sim, `pivot::tests`, on
`$RON_RELEASE_TABLE_280`): red on the base, "92 cells disagree"; green built. `row_132_s_missile_cruiser_4_140
_launches_from_the_float_s_cell_on_3831` (rondata, `held_eighteenth`): `tools/mutate.py` with
`release_offset_at` ignoring piece 280's lists holds, `(51208, 20887, 101)` against `(51207, 20887, 101)`.

**The next word.** 4328, units record 153: `4/153` (`TypeIndex` 355), its figure at (13656, 26904, z 27) ours,
(13674, 26949, z 26) theirs; guys range 4640 the same; world records 3077 and 3167 beside it
(`print_ranges … run2246/map-18 4326 4328`).

**What is not established.**
- ~~Piece 300's (Advanced Battleship) twelve `float_lands`, the other half of parked 3849c: the same sweep on the same
  packet, `pivot 300 <node> <anim> <time> <restrictions>`; no word has named them.~~ Swept by item 5161 (§62): 40
  cells on nodes 0 and 8, the rest empty on every cell.

### 35.8 Row 132 from 4328: a re-typed patriot's figure stands on its point (item 5146)

**The unit** (`print_ranges … run2246/map-18 4324 4328 --rec units:153 --all`, no take). `4/153` is The Senator
(TI 353, land, three figures) to 4327 and The President (355, one figure) on 4328, on both sides: seat 4's Senate
re-types its patriot ([`Sim::senate_gov_hero`]). Both put the unit on (13674, 26949), the point it stepped to that
frame, and both write the figure's `des` and `last` there. Only guy 0's `x`, `y`, `z` part: ours (13656, 26904, 27),
the point 4327's figure held; theirs (13674, 26949, 26). World records 3077 and 3167 are its collision disc.

**The rule** (`Unit::set_type@00612fa0:303`–`310`, `Guy::set_new_location@005d86f0`). The `NORMAL` tail calls
`set_new_location(guy i, x, y, 1)` for `i < guy_mark`; it carries the disc by `CollCheck::move_unit` (not air, a
squad figure), writes `+0xc`/`+0x10` from its arguments and `+0x14` from the ground for a land type, then `last`.
Guy 0 trails its unit by one `Guy::move`, so on a frame the unit stepped the figure stood behind it. Ours' seat wrote
`last` alone. Built: `seat_guy(0)` puts `movement.body` on the unit's point, then [`Sim::coll_follow`] and
`coll_follow_off_map` carry the disc as a step's do. The speeds are not written.

**The value diff** (run2246, 4328). Units range 17627 and guys range 4640, `4/153` guy 0: `x` ours 13656 → 13674,
`y` 26904 → 26949, `z` 27 → 26, theirs 13674, 26949, 26; world 3077 bytes 23, 25, 27 `0xfe` → `0x7e` and 3167 bytes
22, 24, 26 `0x23`/`0x3b` → `0x27`/`0x3f`, theirs. `print_ranges … 4326 4340` reads 0 ranges.

**The score.** Row 132 (run2211, 11,846 states): units 4,328 → 4,873, the first parting 4328 → 4873 (units); every
line moves (guys and world 4,874, ammo 4,893, items 9,162), and ours is over on 11846, the original's tick (11773
before): `GAME_END` 72 → 73 of 74. `repin_held.py --row 132 --write`.

**Tests.** `row_132_s_senator_4_153_re_typed_the_president_stands_on_its_point_on_4328` (rondata, `held_eighteenth`):
`tools/mutate.py` dropping the body's seat holds, `((13674, 26949), (13656, 26904))`.

**The next word.** 4873, units record 0: who=0's `0/0` (TI 77, at (24168, 63336)) holds one order in theirs, none
in ours (`orders.count` 0|1; theirs' ranges 12 to 16 alone, call sites `0x4860c3`..`0x4860df`, `0x7303be`,
`0x46df67`); `print_ranges … run2246/map-18 4869 4873`.

**What is not established.**
- A squad figure past guy 0 below `guy_mark`: the loop seats it on the unit's point too; ours' `seat_guys` seats the
  followers by their tracks. No word has walked a re-type with `guy_mark > 1`.

## 36. Parity held out, eighteenth: row 12 from 12280 (item 5114)

**The leaf, both sides** (row 12, Nile Delta, age 0, Huge, eight seats; run2205's sums, run2227's ranges from 12276
to 12530). `score_recording` on the base: every line agrees to 12279, and units parts first on 12280.
`print_ranges … run2227 12277 12280 --rec units:25`: who 6's `6/25` (unit slot 446) is a **Dromon** (TI 324,
`DROMON`, sea). Through 12279 it holds a move to (53448, 13608) over a non-mandatory attack on who 5's `5/46`, with
`near_o` 2009 and `near_who` 2 on both sides. On 12280 ours reads `near_o` 46, `near_who` 5, and theirs still 2009
and 2. `5/46` is a **Transport Barge** (TI 320). On 12281 ours' captain retarget pops the move and takes the Barge
in reach. Theirs keeps the move, and the guy parts on 12282.

**The writer.** An env probe on ours (reverted whole) printed `6/25`'s search on 12279, `do_move`'s chase look
(`25 + 12279 ≡ 0 mod 16`). It runs from (53489, 13071) with `max_dist` 4608 and the word 1, `UNITS`. Who 2's
`2/2009` at (52992, 11520), 936 off, is valid and refused by the word. The Barge, 1296 off, is the first candidate
kept, so ours wrote 46. An empty search would have cleared theirs to −1, so theirs either did not search or searched
with a word that walks buildings. `find_nearby_target@00648da0`'s computer arm (`648fe5`–`648ff6`, `docs/COMBAT.md`
§33.7) rewrites a word of exactly 1 to 0 for a computer at difficulty 0. Who 6 is one. §33.5 had carried that step
as not taken, "nothing on disk passes `flags = 1`", from before item 3355 gave the chase look its word.

**The value diff.** On 12280: units range 5995, record 25 (`6/25`), `near_o` 46 → 2009 and `near_who` 5 → 2, theirs
2009 and 2. `score_recording` reads **24,001 of 24,001 states on all twelve lines**: units 12,280 → 24,001, and
every other line to its end. Row 12 is whole. Test: `a_computer_s_units_only_search_walks_buildings_too` (sim).
`tools/mutate.py` with the rewrite's condition made false exits 101, the killer red on its first assertion.

**What is not established.** The arm's semaphore term is not modelled (`docs/COMBAT.md` §33.5). Which of who 2's
buildings `2/2009` is was not read. Ours' slot is `Building(96)`, `valid_target` true and unarmed.

## 37. Parity held out, eighteenth: row 92 from 6979 (item 5120)

**The word.** Row 92 (run2209's sums, East Indies, age 6) parts first on groups on 6979: ours 305559799, theirs
2888464810, on this item's base as pinned (`score_recording`, every line at its pin). The driver's solve fitted one
byte, record 417's `id..march[48]` 0 → 179, the low byte of `role` (`+0x34`) on a cleared slot of seat 6. Ours'
record 417 reads `Groups::clear`'s image on 6977 to 6980 and changes on none of them, so the fit was noise.

**The direction.** Of the eleven records ours changes on 6979, record 463 (seat 7, slot 15) is new: a one-building
group, `num` 1, `buildings` 1, `list[0]` 2000, `stamp` 6978, with `last_group[7]` moving 456 → 463. **Theirs' sum is
ours with record 463 and `last_group[7]` both held at 6978**, an exact fit (a probe reverting every subset of the
changed records against theirs' sum; one subset fits). So theirs wrote no group on that tick. The two other
hypotheses tested, the same group in another of seat 7's free slots and another building in it (1900 to 2399), fit
nowhere.

| state | record | field | ours (base) | theirs | ours (this tree) |
|---|---|---|---|---|---|
| 6979 | groups 463 (seat 7, slot 15) | `num`, `stamp`, `buildings`, `list` | 1, 6978, 1, [2000] | 0, 6902, 0, none | 0, 6902, 0, none |
| 6979 | groups −1 | `last_group[7]` | 463 | 456 | 456 |

**The rule.** Record 456 (seat 7, slot 8) holds, from 6942, the building group `[7/2000]` pushed onto army 7/2's
emptied slot. Its `army` is 2, which `copy_group@006fa690` leaves. Army 7/2 is still valid and names slot 8, with no
member. On 6978 the AI pushes `[7/2000]` again. `Groups::push_group@0070f9e0` asks
`Group::equals_group@00708000` of `last_group`'s record: `who`, the count after `normalize` on both, `buildings`
(`+0x49`) and the list, member by member. It asks nothing of an army. The record equals the push, so the slot is
reused and nothing is written. Ours' `push_buildings_group` refused equality whenever a valid army named the slot.
It now refuses only an army with a member left. That is the case in which `group_slot_image` prints the army's
record, not the pushed one.

**The score.** Row 92: groups agree 6,979 → 8,787 states, units 7,030 → 8,726, and the first parting moves 6979
(groups) → 8631 (leaders). Every other line holds its pin. Test: `a_building_pushed_again_onto_an_army_s_emptied_slot_reuses_it`
(sim). `tools/mutate.py` restoring the army refusal exits 101, and the killer goes red on `equals_group reuses the
army's slot`.

**What is not established.**
- The caller of either push of `[7/2000]` (6942, 6978) was not read in theirs. Ours seats both through
  `push_buildings_group`, and theirs' sum agrees on 6942's record.
- When an army with members names the slot, ours still refuses equality. The record there is the army's own units
  group, whose `buildings` byte is 0, so `equals_group` refuses it in theirs too. This holds unless an army's group
  carries a building, which no take shows.

### 37.1 Row 92 from 8631: the Armageddon count shuts the nuke two short of the end (item 5129)

**The word.** Row 92 (run2209's sums, East Indies, age 6, eight seats on four teams, `STARTING_RESOURCES` 7) parts
first on leaders on 8631: ours 2521170127, theirs 3699441960. The driver's solve fitted one byte three times (leaders
records 1, 4 and 6, each 0 → 89) and 302 two-byte fits, and settled nothing.

**The take.** Run2270, the row's file from 8627 to 24,000 with the ranges of units, groups and leaders
(`RNG_MASK=0xa1`; DECISIONS 170 §5: every line's ranges to 24,000 ran about 60 GB raw at run2236's rate, against a
project already past its budget). `print_ranges … run2270/map-18 8627 8631`: 8627 to 8630 agree, and on 8631 one
record parts, leaders record 7, two ranges of its `make_list`.

**The value diff, on 8631** (leaders record 7, `make_list`, `--rec leaders:7`; `MakeObject` `t`, `val`, `cat`):

| slot | ours | theirs |
|---|---|---|
| 0 | Sub (TI 338) 9,999,999, cat 6 | the same |
| 1 | Battleship (TI 349) 6,982,784, cat 6 | the same |
| 2 | **Nuclear Missile (TI 315, `0x13b`) 1,920,000, cat 6, escrow 1** | Cruiser (TI 329) 1,693,800, cat 6 |
| 3 | Cruiser (TI 329) 1,693,800 | Fishermen (TI 317) 156,000, cat 4 |
| 4 (cat 4's) | Fishermen 156,000 | the same |

Both cleared the list on 8630, and `make_me` ranks slots 0 to 3 alone, the rest being each category's best. So theirs
offered no nuke at 1,920,000 or above 156,000, where ours did. **The direction**: theirs refused; ours offered.
A probe (`RON_PROBE_5129`, four commits from `5188c378e`, reverted whole) printed ours' nuke arm for who=7 on every
sweep from 7833: `missile_value` 2,400,000, one nuke queued and none held, two silos, six wars, every enemy open
(no shield held or queued), difficulty 4; the tail's `want` 4 over 5 gives 1,920,000. The same offer stood on
8430, where the line agreed.

**The rule.** `create_units@006c40a0:526`–`:532`: the nuke arm, past `get_diff() > 1`, asks
`get_nukes() + game->armageddon < Game::get_armageddon@00594020() − 1` before its leader census. `Game::armageddon`
(`+0x6e0`) is the world's count: `Nuke::do_damage@0092bc80:118`–`:125` adds one for each effect on its 110th frame
(`(t − 1) / 110 < 1 ≤ t / 110`), unless `STARTING_RESOURCES` is 8, when the game has more than one nation (or
`semaphore[0] & 4`). `gain_tech@006dcb60:505`–`:513` takes two off when a leader gains the Missile Shield, the
prerequisite of the bonus "Armageddon clock turned back by 2", floored at 0. `get_armageddon` is
`ARMAGEDDON_PER_TEAM × num_sides + ARMAGEDDON_PER_NATION × num_nations + ARMAGEDDON` (2, 1, 4 in `rules.xml`), tripled
under `STARTING_RESOURCES` 7: `(2 × 4 + 1 × 8 + 4) × 3` = **60** on this lobby. `Object::do_launch@0064f3b0:445`
shuts a silo whose head is a nuke at `armageddon ≥ get_armageddon() − 2`. Ours carried none of it: the gate and the
silo read it as open (AI §158, "What is not established").

Ours' walk lands 59 nukes by 8619. The count is 57 on 8430's sweep (landings to 8320) and 58 on 8630's (to 8520, the
58th being who=2's of 8366): `1 + 57 < 59` offers the nuke, `1 + 58 < 59` does not, as theirs. The limit is
derived from the lobby and the constants, not fitted to the two sweeps.

**Built** (`combat/nuke.rs`): `Nukes::armageddon`, moved in `Sim::nuke_do_damage`; `Sim::get_armageddon`, with
`num_sides` as `Game::init_teams@0058ae70` counts it (the occupied teams 0 to 3, and each seat on none);
`Sim::nuke_arm_open`, read by `missile_value`; `Sim::silo_may_launch`, read by `silo_strike`;
`Sim::armageddon_turned_back`, called by `Sim::gain_tech`; `ARMAGEDDON`, `_PER_NATION` and `_PER_TEAM` in `Tuning`;
the embargo's world term (`NUKE_EMBARGO_WORLD × armageddon`, shipped 0).

**The score.** `print_ranges … run2270/map-18 8627 8800` reads **0 ranges** (units, groups, leaders). Row 92 against
run2209's sums: leaders 8,756 → 10,447 states, units 8,726 → 10,438, groups 8,787 → 10,438, builds 8,727 → 10,473,
world 8,788 → 10,440, and the first parting moves 8631 (leaders) → 8801 (builds, first parted on 8727 before). With item
5128's dock arm merged (§35.4), builds agrees 10,476 and first parts on 10456, so the row's first parting is **10438
(units and groups)**, lines run2270 holds, a line run2270 does not hold. Tests:
`row_92_s_armageddon_is_sixty`, `the_count_moves_on_an_effect_s_110th_frame_and_shuts_the_nuke`,
`the_missile_shield_turns_the_clock_back_two` (sim, `combat::nuke::tests`). `tools/mutate.py` opening the nuke arm's
call site exits 101: row 92's leaders part on 8631 again.

**What is not established.**
- `semaphore[0] & 4`, the other half of the count's `or`, is not carried; every game on file has more than one nation.
- The world's end at the count (`Game::check_victory@005926b0`, every score part but one zeroed) is not built: the
  silos stop two short of it, and no game on file reaches it.
- `get_nukes`' in-flight subtraction is still zero here (AI §158).
- `num_nations` is read as the seats; `Game::num_nations`' writer was not read.

### 37.2 Row 92 from 10438: a pool slot two armies list is the linked army's record (item 5131)

**The first act, no take.** `print_ranges … run2270/map-18 10434 10438`: 10434 to 10437 agree. On 10438 three of
who=5's units part on `group` alone: the Howitzer `5/1` (TI 271, land) and the AA Battery `5/71` (TI 282, land), ours
−1, theirs 334; the Special Forces `5/90` (TI 75, land), ours 334, theirs 337. All three left army 1's group 323 on
that tick (66 → 62 members, with `5/146`, alike on both sides); both sides gave `5/1` and `5/71` the same orders and
`5/90` the same move to (56472, 45720). `--rec groups:-1` (added here: every record of a line) over 10436 to 10438:
on 10437 record 334 still lists army 0's `5/64`, `5/65`, `5/67` (`num` 3, `army` −1), whose own `group` reads −1 on
both sides; on 10438 theirs' 334 is `army` 4, `num` 2, `[1, 71]`, `stamp` 10437, and `5/90` sits alone in 337.

**The direction.** `RON_DEBUG_ARMIES=10436-10438` on the solve walk: ours' army 5/4 takes `5/1` and `5/71` on 10437
and its group is pool slot 14 (334), and army 5/0, emptied and unlinked, still names slot 14 too. A probe
(`RON_PROBE_5131`, `f9fa97980`, reverted whole as `865757f3d`) printed the two joins on 10437, both from
`add_to_army < work < process_unit`: `5/1` by the push arm (no group), `5/71` into slot 14. `5/90`'s move push then
asked `get_open_slot`, whose seat for slot 14 was army 0 (the first valid army naming it, its list empty), so the slot
read open, its tail cleared `5/1`'s and `5/71`'s `+0x80`, and the push took it.

**The rule.** The original has one record per index. `Army::add_unit@006f9f40` pushes a stack group and
`Army::add_group@006f8c00` writes the army's number into that record's `army` (`+0x8`); `Army::normalize@006f9b50`
drops a group only through `Army::remove_group@006f8b50`, which asks the record to name the army. Army 0's record was
unlinked (`army` −1) before army 4's push took the index, so army 0 still lists 334 and army 4's record is the one there:
`get_num` reads 2, and `get_open_slot` passes it. `Sim::pool_army` answers the index with the linked army where two
list it, the first otherwise; `pool_seat`, `pool_record` and the groups line's slot image read it.

**The value diff, on 10438** (run2270, units and groups):

| record | field | ours (base) | theirs | ours (this tree) |
|---|---|---|---|---|
| units `5/1` | `group` | −1 | 334 | 334 |
| units `5/71` | `group` | −1 | 334 | 334 |
| units `5/90` | `group` | 334 | 337 | 337 |
| groups 334 | `army`, `num`, `list` | −1, 1, `[90]` | 4, 2, `[1, 71]` | 4, 2, `[1, 71]` |

With the build `print_ranges … 10437 10600` reads 10438 whole; the next parting is 10439, units `5/64` (TI 102), which
theirs sends toward (56232, 23784) with a 23-node path, and ours leaves standing.

Test: `a_slot_two_armies_list_is_the_linked_army_s_record` (sim, `groups::group::tests`); `tools/mutate.py` answering
the first army (`&& false` on the linked arm): `mutation: held — zsh exited 101`, that test red.

**What is not established.**
- ~~Army 0 still lists 334 in the original, so its `normalize` counts `5/1` and `5/71` as its own and its orders reach
  them; this crate keeps army 0 on slot 14 with an empty list. The next parting, `5/64`'s move on 10439, is army 0's
  member and may be that sharing.~~ Its join is: §37.3.
- ~~Two linked armies on one index are not handled; no game on file was seen to hold them.~~ Row 40's who=7 holds
  them on 4459: §40.

### 37.3 Row 92 on 10439: an unlinked army's join lands in the index's record (item 5133)

**The first act, no take.** `print_ranges … run2270/map-18 10435 10439 --rec units:64` (the record is `o`, printed for
every `who`): 10435 to 10438 agree. On 10439 both sides write `group` 334 on army 0's old squad, the captain `5/67`
and its figures `5/64`, `5/65` (TI 102), out of every group since 10437. Theirs' record 334 (army 4's since 10437)
reads `num` 3, `list [1, 71, 67]`, `stamp` 10438, `role` 1379328; ours' reads `num` 2, `[1, 71]`, `stamp` 10437,
`role` 328704. Theirs gives the squad moves toward army 4's target ((56232, 23784), (56280, 23640), (56280, 23928));
ours gives `5/64` none and leaves `5/65` its old move to (39000, 25848).

**The direction.** Ours' armies on the tick (`RON_DEBUG_ARMIES`, a probe reverted whole): army 0, emptied and unlinked
on pool 14 (index 334), re-joins `5/67` into **its own** list (`[67]`) while army 4 keeps `[1, 71]`. The single append
is the same on both sides (`Group::add`'s `get_num` normalize leaves the captain alone, GROUPS §23); the record it
lands in is not. `Army::add_unit@006f9f40` calls `Group::add` (vslot `+0xc`) on `groups[+0x54]`, the one record at the
army's first index, and moves the army's own `+0x10`/`+0x14` by the record's change. Army 0's first index is 334,
which army 4's push took on 10437 (§37.2), so the original's append is army 4's member.

**The rule.** `army_add_unit`'s seated arm adds through the seat [`Sim::pool_army`] names when the army's group is
unlinked; the counts stay the caller's.

**The value diff, on 10439** (`print_ranges … 10437 10800` on this tree):

| record | field | ours (base) | theirs | ours (this tree) |
|---|---|---|---|---|
| groups 334 | `num`, `list` | 2, `[1, 71]` | 3, `[1, 71, 67]` | 3, `[1, 71, 67]` |
| groups 334 | `stamp`, `role` | 10437, 328704 | 10438, 1379328 | 10438, 1379328 |
| units `5/67` | `orders_x`, `orders_y` | 38940, 25640 | 56280, 23928 | 56280, 23928 |

**The frame stays 10439.** Theirs also pushes record 339 holding `[64, 65, 67]`, `num` 3, `ox`/`oy` (56232, 23784),
`stamp` 10438, `form_num` 3, and `last_group` reads 339 (ours 338); `5/64` and `5/65` take its formation moves. Ours
pushes nothing for the squad on 10437 to 10439 (a probe on `push_group` and `group_action_move_near`, reverted whole)
and moves `5/67` alone.

Test: `an_unlinked_army_s_join_lands_in_the_index_s_record` (sim, `groups::group::tests`); `tools/mutate.py` turning
the arm off (`.filter(|_| group.unlinked && false)`): `mutation: held — zsh exited 101`, that test red.

**What is not established.**
- ~~Which writer moves `5/67` in ours and pushes the squad as 339 in theirs. That is the next leaf.~~ Theirs'
  `Unit::add_to_army` walk; ours moved none of the three on this tree: §37.4.
- Army 0's own membership: the original's army counts the record's members (`5/1`, `5/71` too); ours keeps army 0's
  list as it was.

### 37.4 Row 92 on 10439: an unlinked army's joiner walks to the index's record (item 5141)

**The direction.** Theirs acted (`docs/journal/2026-12-09-item-5141.md`, run2270). `Unit::add_to_army@005f7740`
normalizes the army it found and sends the joiner `go_to_unit` toward `ArmyData::get_unit(0)@006f9df0`; both read the
record at the army's index. Army 0, unlinked on 334, reads army 4's `[1, 71]`: `5/67` walks to `5/1`, and theirs
pushes the squad `[64, 65, 67]` as 339. Ours read army 0's empty list and ordered none of the three.

**The rule.** `Sim::army_walk_target` (`groups/group/pool.rs`): an unlinked army on another army's index
([`Sim::pool_army`]) walks its joiner to that record's first live member.

**The value diff, on 10439**: `5/64`, `5/65`, `5/67` `orders_x`/`orders_y` ours (base) (38974, 25754), (39000,
25848), (38940, 25640), theirs and this tree (56232, 23784), (56280, 23640), (56280, 23928); groups 339 `num` 0 → 3;
`last_group[5]` 338 → 339. The score test: the first parting **10439 → 10469** (units, groups, guys, world). Test:
`an_unlinked_army_s_joiner_walks_to_the_index_s_first_member`; its mutation held (exit 101).

**What is not established.** Army 0's own counts, which ours writes from its list; ~~who fills 334 with 43 units on 10468, the next leaf~~:
the 43 are what army 4's close leaves, §39.

## 38. Parity held out, nineteenth: the Huge map with eight seats (item 5126)

**The rule** (DECISIONS 179 §4, the row rule's second form: a battery is a residue and a map size): residue 0's eight
rows, the first battery's (rows 0, 20, …, 140: four East Indies, one New World, one Great Sahara, two Great Lakes by
`MAP_STYLE`), again on `MAP_SIZE` 5 with the eighteenth's recipe (§31): eight seats, the lobby's own two and the six
nations of item 5100's Huge lobbies, four teams of two by place (0, 1, 0, 1, 2, 3, 2, 3), to 24,000 with the
fifteenth's human. The first battery played these lobbies at their own size with two seats; the original had not
played any of them at the Huge size with eight. Row 160, the ninth of residue 0 now that `Start:` counts 164, is past
the rule's eight rows a battery and in neither.

**The declaration is item 5126's first commit** (`d97d417e2`, pushed before any file): `held_nineteenth.rs`,
`NINETEENTH_EIGHTS` (the eighteenth's), `HELD_OUT_NINETEENTH` and `NINETEENTH_HUMANS`, printed by
`RON_HELD_OUT_PRINT=19` and held by `the_nineteenth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats`. Every row's
lobby holds two seats of its own and gives the rule a human; none refuses. Every row builds at 90 by 90 but row 20,
whose New World (`MAP_STYLE` 16) `Game::init` widens by eleven tenths to 100 (`docs/START.md` §2, step 1). The
battery `NINETEENTH` is `run2258 + k`, on `BATTERIES`, off `SPENT`, with its seam walk and an empty `FALLBACK` row;
`a_battery_s_rows_are_the_row_rule_s` holds it to residue 0 at the Huge size, and the Huge map's next is residue 10.
Its rows are the first battery's numbers, so `repin_held.py` finds them by run (`REPLAYED`) and keys its log by row
and run. `ORDINALS` names the twentieth.

**As found, 1 of 8 whole** (`NINETEENTH_LINE` (0, 0) → (1, 8); runs 2258 to 2265, `docs/RUNS.md`). Each row's first
parting, ours then theirs:

| row | map, start age | run | states | whole | first parting |
|---|---|---|---|---|---|
| 0 | East Indies, 0 | 2258 | 24,001 | 1 | units, groups 3585 (2358939318, 1327862479; 1825702610, 1463485251) |
| 20 | New World, 0 | 2259 | 24,001 | 1 | leaders 8376 (653464053, 1640174066) |
| 40 | East Indies, 2 | 2260 | 15,334 (closed on 15333) | 1 | ammo 4134 (2422455903, 3603414672) |
| 60 | Great Sahara, 3 | 2261 | 6,063 (closed on 6062) | 3 | units, ammo, guys, leaders, cities 5815 (units 3746579952, 300967629) |
| 80 | Great Lakes, 4 | 2262 | 7,261 (closed on 7260) | 9 | ammo 3563 (3336263149, 2684377186); units, leaders 3578 |
| 100 | Great Lakes, 7 | 2263 | 5,281 (closed on 5280) | 12 | none |
| 120 | East Indies, 0 | 2264 | 24,001 | 1 | units, groups 4852 (4136562601, 2622342448; 216074938, 2383415641) |
| 140 | East Indies, 0 | 2265 | 24,001 | 1 | leaders 5957 (1708855651, 3136491877) |

- **No East Indies row parts at state 0**, where three of the eighteenth's did before item 5101: the four here
  agree on every line to 3584 or later.
- **Row 80 is the nearest whole**: nine lines whole, and its three parted lines agree on all but one to four of
  7,261 states (ammo 7,257, units 7,260, leaders 7,260).
- **The game's end** (`GAME_END` (69, 70) → (71, 74), `ENDS` with the four closed rows): rows 80 and 100 end on the
  original's tick, row 60 one state early (6062 against 6063, parted on 5815), row 40 early (9671 against 15334).
- **The strata** (`AS_FOUND_BY_START_AGE`): first-age (26, 43) → (26, 47), none of rows 0, 20, 120 and 140 whole;
  later-age (14, 45) → (15, 49), row 100 whole.
- **The takes' length and size.** Run2258 to run2265 ran 15:04 to 18:14 −05:00 on 2026-12-08, one at a time on lane
  1, every filed one `success`. Run2259 relaunched once on a page fault after 4.1 s, the one run2259 and run2261's
  first take share (a read of 0x4ECD at 0x7BF21139). **Row 60 took three tries**: two dead takes (an exit 5 before
  frame 0 and a page fault, then an exit 9 and two stalls at the 120 s limit) were moved aside whole
  (`~/ron-golden/run2261-dead1`, `-dead2`), row 80 played on the lane between them, and the third take ran with
  `--stall-seconds 600` and no relaunch. The four that ran to 24,000 took 1,717 to 2,120 s. The take directories hold
  10 GiB together by `du`, 356 MiB to 3.5 GiB (run2260).

**What is not established.** Whether row 60's two dead takes were the lane's or the row's: the third ran clean with
a longer stall limit, and nothing in their logs names a cause. Whether the seven parted rows part on one rule or
several: no leaf is read before the last pin (DECISIONS 170 §4). The solves are in item 5126's journal. The seam
walk (`held_seams`) was not run: 129,943 states in one test, past the 1,800 s clock (parked 5103b's ground).

### 38.1 Row 60 from 5815: the caravan's partner walk goes leader by leader (item 5135)

**The frame.** `print_ranges … run2282/map-7 5813 5815`: 5813 and 5814 agree; on 5815 thirty-eight ranges part. The
first is who=7's Caravan `7/2319` (TI 59, land), units record 42, `order.trade`: `oxx` 2000 ours, 2013 theirs;
`whose` 7 and 5; `uid2` 0 and 28. The cities' `vans[k]` entries are `(caravan slot, leader)`: the caravan is who=7's
slot 5, homed on who=7's city 3 (record 25, `o` 2032), which takes `(5, 7)` on both sides. Ours links it to who=7's
city 0 (record 5, `o` 2000; `vans.length` 6 → 7), theirs to who=5's city 1 (record 13, `o` 2013; `vans.length` 3 →
4, `trade_val` 504 → 512, its recompute). Leaders record 5's `flags` byte 3, 0x00 and 0x02, is who=5's ledger
`dirty` (§20) off that recompute. Theirs' 3,355 `PathFinder::calc_road_cost` draws on trace frame 5814 are the
road search the link starts.

**The rule.** `Unit::do_trade@005ed270`'s partner loop steps `leaders.list` by `0x6eec` from leader 0 and, inside,
each leader's own `num_cities` (`+0x408`), replacing the best only on `local_40 < iVar8`. This crate walked the
global city array, which mixes owners. The two partners tied, and theirs reached who=5's city before who=7's. Built
in `Sim::pick_trade_partner`: the candidates in owner order, the array's order within an owner (`docs/CARAVAN.md`
§4).

**The value diff, on 5815**:

| record | field | ours (base) | theirs | ours (this tree) |
|---|---|---|---|---|
| units 42 (`7/2319`) | `order.trade` `oxx`, `whose`, `uid2` | 2000, 7, 0 | 2013, 5, 28 | 2013, 5, 28 |
| cities 13 (who=5's city 1) | `trade_val`, `vans.length` | 504, 3 | 512, 4 | 512, 4 |
| cities 5 (who=7's city 0) | `vans.length` | 7 | 6 | 6 |
| leaders 5 | `flags` byte 3 | 0x00 | 0x02 | 0x02 |

`print_ranges … run2282/map-7 5813 6062` on this tree: **0 ranges differ**, to the original's close on 6062. The
score (`the_nineteenth_held_out_games_score_as_pinned_rows_40_to_100`): row 60 every line 6,063 of 6,063, the game
whole, from three lines whole and a first parting on 5815; ours' end 6062 → none. The nineteenth reads **2 of 8
whole** (`NINETEENTH_LINE` (1, 8) → (2, 8)) and joins `SPENT` at this leaf. Row 60 is over on 6063, the original's
tick (6062 before): `GAME_END` (71, 74) → (72, 74), `ENDS` unchanged.
Test: `a_tied_partner_goes_to_the_lower_leader_s_city` (sim; `tools/mutate.py` removing the owner sort: `mutation:
held — zsh exited 101`).

**What is not established.** The two partners' values were not printed: the tie is inferred from the listing's
strict compare and the diff closing, not measured. Ties in `find_trade_city` and `city_can_trade`
(`Search::valid_filter`'s arm) still walk the array; neither is in this row's frame.

### 38.2 Row 80 from 3563: the Royal Mameluke's walking release (item 5134)

**Row 80 is whole: 9 → 12 of 12 lines, 7,261 of 7,261 states to the original's close on 7260** (`score_recording`
on run2262). Its first parting goes from 3563 (ammo; units and leaders on 3578) to none, and `NINETEENTH_LINE`
(2, 8) → (3, 8), after §38.1's row 60. The seam walk's fallback on the nineteenth goes from `(80, 2)` to none.

**The key, by probe** (`RON_PROBE_5134`, committed and reverted whole): on 3563 `launch::launch_point`'s fallback
fires for who=7's `7/28`, the **Royal Mameluke** (unit type 148, `TypeIndex` 198, land), on piece 148, `CHAR_ATTACKWALK`
(anim 10) at start 7, node 0, from its own square (32851, 62721). The direction is ours: our walk took the fallback,
and the original's round left the pivot's release node. Piece 148 is a `<RESTRICTION node="4">` pivot piece, so the
round is a `pivot::RELEASES` row's. Item 4559 had built its six `CHAR_ATTACK1`..`3` rows by `init_position` on
run1579's packet and parked its two `CHAR_ATTACKWALK` keys, frames 7 and 21 (4559a), because no packet stored the
piece and `init_position` faulted for want of the walk.

**The measure.** No packet of the 201 on disk stores piece 148, so run2283 is a packet on row 80's own file at
logger frame 3562 (`docs/RUNS.md`). It stores seventeen entries. Its `(4, 0, 0)` is `(0.0, −1.48, 31.05)`, which is
the `NODES` row 4559 assumed, and the six attack keys match the rows bit for bit. The walk's two keys are new, and
their pivot node moves with the frame, as no attack frame's does: `(0.4555, −1.8126, 32.5835)` at 7 and `(0.3874,
−1.9154, 32.7431)` at 21. Each row is the entry pair in millionths. Its `float_lands` are the cells where
`get_position`'s pivot arm on the packet (361 facings × 256 turret steps) truncates differently from the exact form:
two at 7 and one at 21. `pivot::tests::the_original_s_release_agrees_on_every_cell_for_item_5134` reads the sweeps
(`$RON_RELEASE_TABLE_5134`) and was red with three cells before they were entered.

| row 80, 3563 | field | ours before | theirs | ours now |
|---|---|---|---|---|
| ammo record 6 (`7/28`'s round, `gpiece` 60162, `whom` 4) | `launch_x, launch_y` | 32851, 62721 | 32709, 62719 | 32709, 62719 |
| ″ | `sz` | 36 | 245 | 245 |
| ″ | `angle`, `v1z`, `dx` | with the launch | | theirs' |

`print_ranges … run2276/map-14 3559 3813` on the built tree: **0 ranges differ** over the take's whole window.

**What is not established.** The walk's second fallback round is taken to be the frame-21 key. The probe printed
only the first (frame 7, on 3563), and the seam walk's empty pin holds only the count.

### 38.3 Row 40 from 4134: the Carrack's float landing at heading 283 (item 5136)

**The frame.** run2278's ranges (`print_ranges … run2278/map-18 4133 4134 --rec ammo:27 --all`): on 4134 one range
parts, ammo record 27, who=7's `7/107`'s round at `2/85` (`whom` 2, `ox` 85): `launch_y` ours 17711, theirs 17710,
with `angle` (ours −1,503,592,448, theirs −1,503,854,592, 2^18 apart) and `dx` (1,124,246,180 against 1,124,246,489),
both read off the launch point; `launch_x` 44825, `sz` 36, `land_x`, `land_y` (42482, 17910) and `total_time` 18 agree.

**The unit, named.** `RON_DEBUG_UNIT=7/107@4120-4134` through the solve walk (`the_sample_s_line_solved_on_a_frame`
with `RON_ADLER_SOLVE_GAME`/`_TAKE`): `TY` 292 Carrack, `TI` 342, sea, standing at (44952, 17640), angle
1,232,994,304, attacking `2/85`; its figure plays piece 292, `CHAR_ATTACK2` (`a12`), and releases node 2's frame-24
event on 4134. `release_rotation` of the angle is **283**.

**The direction: ours rounds.** Both sides add `get_position`'s vector to the figure's integer point and truncate each
axis (`execute_game_events@008e48e0`, `(int)local_2c.v[1]`). Item 4625's sweep of the key
(`sweep-292-2-12-24.txt`, run1579's packet) reads `(-127.17808, 70.99998)` at heading 283: the original's single
lands a hair under 71 and truncates to 70. Ours turns the fitted centroid exactly and reaches `(-127, 71)`. Item 4625
had found it: `fit_bay.py` admits no point that holds this heading with the key's other 360, and the held-key sweep
(`every_held_bay_arm_key_agrees_at_every_heading`) pinned it as its one off key.

**The build.** `launch::BAY_FLOAT_LANDS`, `(piece, node, anim, starttime, heading, x, y)`, one row: the sweep's own
`(-127, 70)` at 283 (`docs/COMBAT.md` §22.3). `launch::bay_offset` reads it ahead of the bay's rotation, and
`launch_point` and both sweep tests read `bay_offset`, so the held keys read 2,079 of 2,079 at 361 of 361
(`HELD_KEYS_OFF` empty) and the Carrack's nine keys agree at every heading. Held by
`the_carrack_s_float_landing_holds_at_heading_283`.

**The value diff, on 4134.** Ammo record 27: `launch_y` ours 17711 → 17710, theirs 17710, and `angle` and `dx` with it.
Row 40 (run2260, 15,334 states): ammo agreeing 4,416 → 4,478, its first parting 4134 → 4478; the row's first parting
**4134 (ammo) → 4460 (groups)**, units on 4476; every other line unchanged. The nineteenth stays 1 of 8 whole.
`print_ranges … run2278/map-18 4130 4384` on the built tree: 0 ranges differ on 4131 to 4384 (4130 holds no set).

**What is not established.** Whether a key no sweep covers lands apart at some heading: the table holds only what a
sweep shows, and the held-key sweep covers every key the lister finds held. The next word, groups on 4460, is past
run2278's ranges (4130 to 4384); run2260 holds its sums alone.

### 38.4 Row 20 from 8376: the census's meeting reads the ally mask as it grows (item 5137)

**Row 20 is whole: 12 of 12 lines, 24,001 of 24,001 states** (`score_recording` on run2259). Its first parting goes
from 8376 (leaders; units and deaths on 8583) to none, and `NINETEENTH_LINE` (3, 8) → (4, 8).

**The word.** The leaders range starts at `who` (+0x8), so byte 140 + 4 × k is `LeaderData` +0x94 + 4 × k, which is
`treaties[k]`, the met bit, and byte 2468 is +0x9ac, `wars`. On 8376 ours set seat 0's `treaties[1]` and seat 1's
`treaties[0]`, and theirs set neither through the take's last state (8626). `wars` follows from the met bit.

**The direction is ours, by probe** (`RON_PROBE_5137`, committed and reverted whole). `RON_DEBUG_MEET` prints `MEET
frame 8375 1 0`, and no `check_ever_seen` meeting stands on that frame. The meeting is step 6 of the census
(`Sim::census_meet`; the lobby's `reveal_map` is 1), with seat 1 testing seat 0. The building that answered is seat 0's
building 67 (type 3, at (26496, 6720)), with `ever_seen` 0x29 (bits 0, 3 and 5). It carries no bit of seat 1's. It
carries seat 3's, and seats 1 and 3 are allied (stored masks 10 and 10). On 8325 seat 3 met seat 0 off the same
building on both sides.

**The rule.** `plan_strategy@006b9620:204`–`265` is one loop over the leaders in order. At leader `i` it ors `i`'s ally
bit into `ally_mask` (+0x6929) when the two are allied both ways, and only then asks `i`'s buildings `is_seen(who,
0)`. `BuildData::is_seen` reads the stored mask, so an ally numbered above `i` has not yet lent its sight. Ours built
the whole mask before the meeting loop (`census_ally_mask`). Step 5 now seeds the own bit alone, and
`census_meet` ors each ally in at its own turn.

| row 20, 8376 | field | ours before | theirs | ours now |
|---|---|---|---|---|
| leaders record 0 (seat 0) | `treaties[1]` (+0x98) | 1 | 0 | 0 |
| leaders record 1 (seat 1) | `treaties[0]` (+0x94) | 1 | 0 | 0 |
| ″ | `wars` (+0x9ac) | 3 | 2 | 2 |

`print_ranges … run2281/map-16 8372 8626` on the built tree reads **0 ranges differ** over the take's whole window.

**Tests.** `ai::ai_census::tests::an_ally_lends_its_sight_only_from_its_own_turn_in_the_meeting_loop` (sim) has two
cases. Seat 1 does not meet seat 0 through ally 3's bit. Seat 3 meets seat 2 through ally 1's bit, which is in by
`i = 2`.

**What is not established.** The census's `ALLY_LOS` arm is still unread (the step's `SEAM`). The original's object
walk also asks `obj_base[2]`'s list, which ours does not walk. Row 140's leaf (item 5138, 5957) is the same met-bit pair
the other way round: there theirs set it and ours did not, and this rule only removes meetings. It was not scored here.

## 39. Parity held out, eighteenth: row 92 from 10469 (item 5143)

**The frame.** `print_ranges … run2270/map-18 10466 10469` on the base: 10466 to 10468 agree. On 10468 both sides'
record 334 is army 4's (`army` 4, `num` 61, `stamp` 10467). On 10469 the groups line parts on the records at index 334
and after it. 45 of who=5's units read `group` 334 in theirs and −1 in ours: the 43 members, plus the captain `5/67`'s
figures `5/64` and `5/65` (TI 102). Among the members are the AA Battery TI 282 and TI 131, 54 and 139.

**The direction.** Both sides move 19 units to army 1's new record (`num` 19, `stamp` 10468,
`[140, 1, 48, 50, 51, …, 136]`). Theirs then keeps record 334 with the 43 members that are left. Its `army` reads −1,
`num` 43, `stamp` 10468, `role` 1379586 and `think_frame` 10466, and each member's `+0x80` still names 334. The tick's
next push (`[136]`'s move to (64584, 20184)) finds 334 held and goes further: theirs pushes 335 and empties it again
(`num` 0, `stamp` 10468), and puts `[136]` on 341. Ours hands 334 to that push. Its record there reads `num` 0,
`order_num` 7, `role` 0, the 43 members' `group` is cleared to −1, and `[136]` lands on 335. So theirs kept the record
and ours cleared it: ours' 334 read open.

**The rule.** `Army::close@006f8ea0` writes the record's `army` to −1 and calls `Group::action_halt`, and does nothing
else. The list stays, and so does every member's `+0x80`. Ours keeps that record as a pushed orphan on its index
(`Sim::seat_closed_group`, `docs/ARMY.md` §22). Army 0 is a different army: unlinked on 334 since 10437 (§37.2), it
still names the index. `Sim::pool_army` answered the index with army 0, the first army naming it when none is linked.
So `pool_seat` gave `get_open_slot` army 0's empty list, the slot read 0, and the push took it. The original holds one
record per index, and that record is the one the closed army left. **`pool_army` now gives an unlinked army the index
only while no pushed record on that index is stamped after the army's own.** The groups line's slot image already read
the orphan when the army's list was empty (`group_slot_image`); `pool_seat` now agrees with it.

**The value diff, on 10469** (run2270):

| record | field | ours (base) | theirs | ours (this tree) |
|---|---|---|---|---|
| groups 334 | `num`, `form`, `order_num` | 0, 0, 7 | 43, −1, 1 | 43, −1, 1 |
| groups 334 | `role`, `think_frame`, `speed` | 0, 0, 0 | 1379586, 10466, 25 | 1379586, 10466, 25 |
| units `5/64`, `5/65`, 43 members | `group` | −1 | 334 | 334 |
| units `5/64` | guy `last_speed`, `x` | 41, 39700 | 30, 39689 | 30, 39689 |
| groups 335 | `num`, `list` | 1, `[136]` | 0, none | 0, none |

**The score** (`the_eighteenth_held_out_games_score_as_pinned_row_92`, re-pinned with `repin_held.py --row 92`): the
first parting moves **10469 → 10477** (ammo, groups, guys, units). Units, groups and guys agree 10,469 → 10,477
states, world 10,474 → 10,480, builds 10,477 → 10,480, deaths 10,492 → 10,707, goods 10,785 → 10,924. Test:
`a_closed_army_s_record_holds_the_index_an_unlinked_army_lists` (sim, `groups::group::tests`). `tools/mutate.py` letting the unlinked army answer (`(!newer || true)`): `mutation: held — zsh exited
101`, that test red on `old does not answer the index`.

**The next word, 10477.** `print_ranges … 10466 10700` on this tree: 10469 to 10476 agree. On 10477 the same 43
members of record 334 read `stance` 1 in ours and 0 in theirs, for example units record 16 (who=5, TI 282). The writer was not read.

**What is not established.**
- ~~Army 0's own counts and walk once army 4 has closed. In the original, `Army::normalize` on army 0 reads record 334,
  43 members and `army` −1, so it counts them. `get_unit(0)` walks the same record, and a later `Army::add_unit` on
  army 0 adds to it. Here army 0 falls back to its own empty list (`army_join_record` and `army_walk_target` both read
  `pool_army`). No state on file shows a join to army 0 after 10468.~~ Answered by §39.1 (item 5147): army 0's
  normalize on 10477 takes the record, and its stance reaches the 39 members.
- Theirs' writer of 334's `army` −1 on 10468 was not read. `Army::close` and `Army::remove_group` both write only
  that field, and the armies probe was stopped before it printed. Ours' record reached the pushed seat, and that seat
  is what the rule reads.
- The tie rule. A pushed record stamped on the same tick as the unlinked army's record leaves the army answering. No
  take shows such a tie.

### 39.1 Row 92 from 10477: an unlinked army's normalize takes the closed record on its index (item 5147)

**The frame.** `print_ranges … run2270/map-18 10475 10477` on the base: 10475 and 10476 agree. On 10477 the 39 members
left on record 334 read `stance` 1 in ours and 0 in theirs, for example units record 16 (who=5, TI 282). With
`--rec units:16` over 10474 to 10477, both sides read 1 through 10476, and on 10477 theirs reads 0. So **theirs acted**.
In the same state, record 334's `role` is 1379586 in ours and 1379330 in theirs: theirs re-ran `find_role` and lost
`0x100` (`ROLE_CIVILIAN`). `num` (39), `stamp` (10475) and the list agree. Also parted on 10477, and gone with the
rule: three members' guy `end_time`/`cur_anim` (records 2, 38, 108), and who=7's planes 52 and 68 (`cruising_alt`,
68's `x`).

**The writer.** A unit's `+0xb1` stance takes a group's write in `Group::action_stance@0070d440`, which opens with
the group's normalize (vslot `+0x14`), so `find_role` re-runs before the stance lands. `Army::set_stance@006f8750`
reaches it for each group slot `+0x54` whose record's `num` is non-zero. `RON_DEBUG_ARMIES=10474-10477` on the solve
walk (`RON_ADLER_SOLVE=groups:10477`) names the army: who=5's army 0, on pool index 14 (record 334 = 5·64 + 14),
status 17 (`MUSTERING | FORMING`), list empty. It ticks on 10477: its counts go from 1 unit to 0 in ours, and
`Army::process@006f93d0`'s dispatch then calls `set_stance(1)` for mustering and runs `do_forming`, whose arm calls
`set_stance(0)`. Army 0 has been unlinked from 334 since 10437 (§37.2), and army 4's record has been the index's since
army 4 closed on 10468 (§39).

**The rule.** `Army::normalize@006f9b50` walks the army's group slots into the groups table and counts the record it
finds. It never asks the record's `army`. `Army::remove_group@006f8b50` is the only reader of that field there, and it
runs only on an empty or building record. So in the original, army 0 counts army 4's 39 members as its own, and its
`set_stance` reaches them. **`Sim::army_take_index_record`, run at the head of `army_normalize_as`: when an unlinked
army's index holds a newer pushed record (`pool_army` defers to it) that is not a building group, the record moves
from its `Pushed` seat to the army's and stays unlinked.** The groups line still images it with `army` −1, and from
then on `pool_army` answers that army on the index.

**The value diff, on 10477** (run2270):

| record | field | ours (base) | theirs | ours (this tree) |
|---|---|---|---|---|
| units, 39 members of 334 (e.g. 16, who=5, TI 282) | `stance` | 1 | 0 | 0 |
| groups 334 | `role` | 1379586 | 1379330 | 1379330 |
| units 52, 68 (who=7) | `cruising_alt` | 1500, 1900 | 1900, 1400 | 1900, 1400 |

`print_ranges … 10476 10700` on this tree reads 0 ranges.

**The score** (`the_eighteenth_held_out_games_score_as_pinned_row_92`, re-pinned with `repin_held.py --row 92`):
the first parting moves **10477 → 10983** (units). Units 10,477 → 11,257 states, groups → 11,570, guys → 11,489,
world → 11,525, builds → 11,539, ammo → 11,602, deaths → 11,705, leaders → 11,526, cities → 11,566, goods → 11,681.
Items 23,993 → 24,001, whole. Test: `an_unlinked_army_s_normalize_takes_the_closed_record_on_its_index` (sim,
`groups::group::tests`). `tools/mutate.py` turning the take off (`if true || …`): `mutation: held — zsh exited 101`,
that test red on `old counts the record's member`.

**The nineteenth's row 40 moves too** (merged with item 5144, §40): who=7's army 7/6 closes on 4569, and army 2,
unlinked on slot 5, takes record 453 at its normalize, which ordered the group toward (46944, 7776) in theirs on 4576
(§40's next word). The first parting moves **4577 → 5138** (units, builds, ammo): units 4,632 → 5,140 states, groups
5,151 → 5,154. `print_ranges … run2301/map-18 4575 4710` on the merged tree reads 0 ranges on every line. Re-pinned
with `repin_held.py --row 40`.

**The next word, 10983.** `print_ranges … 10981 10983` on this tree: 10981 and 10982 agree. On 10983 one range parts:
units record 58 (who=6, TI 121, unit slot 3509, at (3720, 36168)), `unit_masks` 8720524 (`0x85108c`) in ours and
42274956 (`0x285108c`) in theirs. Theirs carries bit `0x2000000`. Its writer was not read. run2270 holds the ranges,
so no take is needed.

**What is not established.**
- Which arm of army 0's tick wrote the 0. `do_forming`'s Aggressive arm is the read; the mustering arm's
  `set_stance(1)` before it changes nothing. No probe split the two, and the state agrees either way.
- The take runs at the army's normalize, not when the other army closes. Between 10468 and 10477 the record stood as
  a pushed orphan. Any other army-0 reader in that window (`army_join_record`, `army_walk_target`) still read its
  own list, and no state on file shows one.
- An empty record or a building record on the index is not taken. `remove_group` leaves the army listing the index
  in both cases, and here the army keeps its own list.

## 40. Parity held out, nineteenth: row 40 from 4460, a push onto an index a linked army lists unlinks that army (item 5144)

**The frame.** `tools/adler_solve.py … run2260/map-18 groups 4460` named no field: no one-byte fit, no drop, revert or
range-revert fit (twelve adjacent-byte fits, all `255 → x` across unrelated records). The take, run2301 (from 4456 to
4710, every line's ranges; `docs/RUNS.md`): `print_ranges … run2301/map-18 4457 4460 --all` reads 4457 to 4459
whole, and on 4460 one range parts, who=7's group record 453 (pool slot 5), with six ranges in the original alone:

| field | ours | theirs |
|---|---|---|
| `army` | 2 | 6 |
| `num`, `list` | 0, `[]` | 1, `[93]` |
| `stamp` | 2500 | 4459 |
| `o_dist` | 180 | 0 |
| `role` | 0 | 262400 (`0x40100`) |
| `new_speed`, `speed` | 0, 0 | 25, 25 |

`ox`, `oy` go to 0 on both sides (the push's `equals_group` normalize), and `order_num` 6, `form_num` 7 and `facing`
1 agree: theirs' record is a copy onto army 2's old one. The member is the Supply Wagon `7/93` (TI 63, land), whose own
`group` reads −1 → 453 and `idle` 0 → 1 on both sides: no draw, one record.

**The direction: both sides pushed; ours reads the wrong army's record.** `RON_DEBUG_ARMIES=4457-4461` on the solve
walk: ours' army 7/6 (status 1, muster (61, 11)) takes `7/93` on 4459 by `Army::add_unit@006f9f40`'s push arm, and
`get_open_slot` hands it slot 5, which army 7/2 still names with an empty list (`units` 3, not yet recounted;
`stamp` 2500). Army 2's members died: `Group::normalize` pruned them and wrote no link, so army 2 is not `unlinked`,
and `Sim::pool_army` (§37.2) answers the first linked army on the index, army 2. The record the groups line, the
seat and `pool_record` read is army 2's empty one.

**The rule.** The original has one record per index. `copy_group` writes the push into it and
`Army::add_group@006f8c00` then writes the pushing army's number into its `army` (`+0x8`). An army that still lists
the index — it waits on its own `Army::normalize@006f9b50`, whose `remove_group@006f8b50` asks the record to name it —
lists a record that names another army, which is what `unlinked` stands for here, as for one `Group::kill` cut
(§37.2 to §37.4). So the push arm (`Sim::army_add_unit`, `crates/sim/src/ai/army.rs`) marks every other valid army on
the index `unlinked` when it seats its own; `pool_army` then answers the pushing army, and `pool_list`, the diff
harness's reader of a slot's members, reads the index through `pool_army` as `pool_seat`, `pool_record` and the slot
image already did. §37.2's open line, two linked armies on one index, is this case.

**The value diff, on 4460** (run2301, groups record 453):

| field | ours (base) | theirs | ours (this tree) |
|---|---|---|---|
| `army` | 2 | 6 | 6 |
| `num`, `list` | 0, `[]` | 1, `[93]` | 1, `[93]` |
| `stamp` | 2500 | 4459 | 4459 |
| `o_dist` | 180 | 0 | 0 |
| `role` | 0 | 262400 | 262400 |
| `new_speed`, `speed` | 0, 0 | 25, 25 | 25, 25 |

`print_ranges … run2301/map-18 4457 4710` on the built tree reads 4457 to 4576 whole. Row 40 (run2260, 15,334
states, `the_nineteenth_held_out_games_score_as_pinned_rows_40_to_100`, 775 s): **the first parting 4460 (groups) →
4577 (units and groups)**; groups agreeing 4,460 → 5,151, units 4,476 → 4,632, and every other line later too
(builds and ammo 5138, leaders 5151, guys 5154, deaths and world 5211, cities 5243, goods 5377, items 5887). Rows 60,
80 and 100 unchanged; row 40 is not whole, so the nineteenth's line does not move.

Test: `a_push_onto_an_index_a_linked_army_lists_takes_its_record` (sim, `groups::group::tests`); `tools/mutate.py`
dropping the unlink: `mutation: held — zsh exited 101`, that test red on `pool_army`.

**The next word, 4577.** Record 453's `ox`, `oy` ours (0, 0), theirs (46944, 7776), `order_num` 6 and 7, `form_num` 7
and 1; `7/93`'s `unit_masks` 8650752 and 8650754, `form_mod` −1 and 50, `path.size` 10 and 20. Theirs orders the
group toward (46944, 7776), 768 short of army 6's `pos` (46944, 8544), on 4576. Ours' army 7/6 holds `[7/93]` at
status 1 through 4568 and is not printed from 4569 (`RON_DEBUG_ARMIES=4460-4574`); army 7/2 still names slot 5.
Which army orders the group in theirs is not read.

**What is not established.**
- The army 2 an unlink leaves keeps its own stale record beside the index; its later normalize, join and walk read
  the linked army's (§37.3, §37.4), and no game on file has shown army 2 act again on this index.
- ~~Whether ours' army 7/6 closing on 4569 is the original's; the lines agree to 4576.~~ It is: record 453 reads
  `army` −1 on both sides from 4569 and its `ox`, `oy` stay put to 4576; 4577 is army 7/2's tick, below.

**4577, read (item 5148; the first act, no build).** `print_ranges … run2301/map-18 4576 4577 --all` on `85efe371d`:
4576 whole, three ranges on 4577, and record 453 reads `army` −1 **on both sides**. The order's point is who=7's
capital: army 4/1 targets `build 7/2000` at (46944, 7776) (`RON_DEBUG_ARMIES` on the solve walk). The frame is army
7/2's 256-frame tick, (4576 + (2 + 7·2)·2) mod 256 = 0. Ours' army 7/2 (status 18, `units` 0, `std` 0, pool 5,
unlinked since 4459, and deferring to army 6's newer orphan since 4569, §39) closes there and moves nothing.
**Theirs acted**: `Army::process@006f93d0`'s disband arm (`num_standard < 1`, valid, no `MUSTERING` bit) calls
`send_here(46944, 7776, MOVE_TO)` on the first live city. `Army::send_here@006f98a0` writes army 2's id into every
populated record at its indices (`+0xc != 0` → `+0x8`) and moves it. Index 5's record is 453, holding the wagon, and
`Army::close@006f8ea0` then writes −1 on that record and halts it. `Army::normalize@006f9b50` at the tick's head
counts that record too (one unit, one captain, the wagon off the standard line), so `num_standard` is 0 on both sides.

| record | field | ours | theirs |
|---|---|---|---|
| groups 453 | `army` | −1 | −1 |
| groups 453 | `ox`, `oy` | 0, 0 | 46944, 7776 |
| groups 453 | `order_num`, `form_num` | 6, 7 | 7, 1 |
| units `7/93` | `unit_masks`, `form_mod`, `path.size` | 8650752, −1, 10 | 8650754, 50, 20 |

**The rule to build.** `send_here`'s write is the link (item 4906, `Sim::army_claim_record`, `ai/army/send.rs`). An
unlinked army whose index holds a newer populated orphan (`pool_army` answers none) takes that record when it claims:
the orphan's list and state become the army's, and `retire_pushed_on` frees the entry. `send_here` claims when that
record is populated as well as when the army's own list is. `close_army` then halts it and re-seats it as an orphan.
`do_forming` and `march_to_target` claim through the same helper, as `+0x8` writes do in the original.

**4577, taken by item 5147; 5138, read (item 5150; the first act, no build).** The rule above was built
(`Sim::army_adopt_orphan` in `send_here`'s claim, `2066dbc4d`), and `print_ranges … run2301/map-18 4576 4710` read
0 ranges. But item 5147's `Sim::army_take_index_record` (§39.1) reaches the same record earlier: at the head of
army 7/2's 4576 tick, `Army::normalize@006f9b50` counts index 5's record 453, and the existing claim then moves it.
The build is reverted (`de1ee7ab9`), and row 40 reads **5138 (units, builds, ammo)** on 5147's tree. The solve
names no field there (builds one one-byte fit among 63 two-byte fits; ammo four births and five deaths; units no
fit). The take, run2313 (5134 to 5388, every line's ranges; `docs/RUNS.md`): 5135 to 5137 agree, and on 5138 one
shot parts. Who=4's building record 2000 (`attack_whom` 2) picks a different unit:

| record | field | ours | theirs |
|---|---|---|---|
| builds 2000 | `attack_ox` | 68 | 28 |
| ammo 37 | `land_x`, `land_y` | 6473, 23644 | 6988, 23499 |
| ammo 37 | `ez`, `total_time`, `accuracy` | 396, 17, 306 | 586, 14, 303 |
| units `2/68` (TI 64), `2/28` (TI 84) | `targeted` | 1, 0 | 0, 1 |

`2/28` stands at (6984, 23496) and `2/68` at (6469, 23641); the shot is launched from (7206, 22201). Both sides
fire on 5138 and pick different targets. Not read: the building's type, whether 5138 is a retarget or the shot's
first pick, and the candidate list each side scanned. The next word is the building's target choice on 5137 to
5138, read from `attack_ox`'s writers (`seams.py --field attack_ox`) with `RON_DEBUG_BUILDS` and `RON_STACKS` on the
solve walk.

### 40.1 Row 40 from 5138: a building counts its owner's grafted General inside (item 5153)

**The direction.** Both sides search once, on tick 5137, with no held target (`attack_ox` −1 on both). `Build::find_target`
walks the same eight candidates in the same order. A probe on the solve walk (reverted whole) gave ours' scores: the
Supply Wagon `2/68` (TI 64; moving, supply, `dmg` 29) values 134,400 at distance 840, so 26,880; `2/28` (TI 84)
values 105,646 at 744, so 26,411; ours keeps `2/68`. run2319's packet (`docs/RUNS.md`; logger frame 5137) runs the
original's `Build::find_target@00622c80` on `4/2000`:

| `4/2000`'s search on 5137 | ours before | theirs (run2319) | ours now |
|---|---|---|---|
| `get_damage` of the eight, in walk order | 6, 9, 9, 29, 9, 10, 6, 6 | 5, 8, 8, 25, 8, 8, 5, 5 | as theirs |
| `compare_target`, `2/68` / `2/28` | 134,400 / 105,646 | 128,000 / 103,019 | as theirs |
| the attacker's `attack` (`get_damage`'s vslot `+0x120`) | 100 | 90 | 90 |
| `BuildData::attack`'s General term: type counted, count | `0x36`, 1 | `0x39`, 0 | `0x39`, 0 |

**The rule.** `BuildData::attack@0062e610` (`62e668`–`62e6a5`) counts `types[GENERAL]` (`+0xd8`) inside when
`LeaderData::tribe_can_type` allows it. When the tribe refuses, it counts the type's vslot `+0x68` on the leader's
`who`, `UnitTypeData::type_graft`: who=4, the Goths, push `0x39`. Ours took the tribe's answer as yes (the seam
`general_refused`) and counted the General line `0x36`, where the TI 353 `4/23` inside the capital sits, adding
`GENERAL_BUILDING_ATTACK × 10`. `BuildData::max_range@0062e470` asks the same question in both of its blocks.
`Sim::general_type_of` (`combat/build_family.rs`) answers both callers through `TechTree::get_graft`, and the seam
is retired. Only one shipped unit grafts the General, so the rule reaches that one nation's garrisons.

**The value diff.** `print_ranges … run2313/map-18 5134 5388` on the built tree reads **0 ranges differ** over the
take's whole window (5134 holds no set). On 5138 theirs' `attack_ox` 28, ammo 37's landing (6988, 23499) and `2/28`'s
`targeted` 1 are now ours. Tests: `a_general_inside_is_the_owner_s_grafted_general` (sim; the seam's answer turns
it red).

### 40.2 Row 40 from 7286: a newborn's figures seat their last angle at INITIAL (item 5155)

**The word.** 5153 landed row 40 on 6721. The merge that met 5151's spellcaster rule moved it to 7286 (guys, units),
re-pinned by the driver at `19bab438b`. `tools/adler_solve.py … run2260/map-18 units,guys 7286` names no field: both
lines part by the same Δa (64501, −1020), and the joint solve places it in no single record. run2325 (`docs/RUNS.md`)
holds every line's ranges from 7282 to 7536.

**The direction.** `print_ranges … run2325/map-18 7283 7286 --all`: 7283 to 7285 agree. On 7286, sixteen ranges part,
the same field on eight figures. Who=1's Trebuchets `1/35` (slot 3552) and `1/95` (slot 3554), TI 266, first stand
on 7286 (`collide_frame` 7285). Each figure's `last_angle` (`+0x1c`) reads ours 1372003669 and 1491307861 (each
figure's own `angle`), theirs 1431655765 (`0x55555555`) on all four. `x`, `y`, `angle` and the `last_x`/`last_y` beside
it agree. Neither figure has taken a `Guy::move` head since it was made: theirs' `last_angle` is the value from birth.

**The rule.** `Unit::init@00612100` writes the unit's `angle` `0x55555555` (`:79`), clears and inits each figure
(`Guy::clear` zeroes `+0x1c`; `:500`–`540`), and seats the unit with `set_new_location(x, y, 1, 1)` (`:549`).
`param_3` hands each figure to `Guy::set_new_location(…, 1)`, which copies the point into `last_x`/`last_y`
(`005d86f0:66–70`). `param_4`'s `Guy::set_angle(guy 0, angle, 1)` writes `last_angle` beside `angle` and recurses
into the crew (`005d9010:33`). So every newborn carries `last_angle` `0x55555555` until a `Guy::move` head
(`005d9240:44–50`), `come_out`'s seat or another snap rewrites it. Ours' `Sim::init_unit` ported the seat's
helicopter half and left each figure's `last` empty, so the guys line (`checksum/guys.rs`, `last.unwrap_or((body.pos,
facing))`) printed whatever the figure faced at the dump. A unit that comes out (`Unit::come_out:518`) or walks
rewrites `last` before any dump reads it, which is why no row met this until a unit turned without either.

**The build, parked.** `Sim::init_unit` calling `Sim::guys_last_on_point` at the seat, the facing still `INITIAL`
(`a67a5eaa4`, with its test `a_newborn_s_figures_seat_their_last_angle_at_initial` at `3908c05dd`; the branch
`worktree-att-5155-build`). On it `print_ranges … run2325/map-18 7283 7536` reads **0 ranges differ**, and row 40
moves 7286 → 8040 (builds; units and guys 9,056 → 9,057 agreeing). **It also breaks a whole row**: row 112 of the
eighteenth (run2210) parts on 11887, units and guys alone, 13,012 of 13,014 states. A floor does not fall to
land a gain, so the build is reverted on the landing (`docs/RUNS.md` run2325; item 5155's journal). The term stands:
who=1's newborn Trebuchets `1/35` and `1/95`, guys `last_angle` ours 1372003669 and 1491307861, theirs `0x55555555`.

**Not established.** Which path makes the two Trebuchets on 7285, and which call turns their figures before the dump
without a `Guy::move` head. ~~What row 112's 11887 is: by the build's reading, a newborn whose `last_angle` theirs
rewrites by a path ours lacks. run2236 holds that state's ranges, so the next word reads it before the build.~~
Answered in §48 (item 5159).

## 41. Parity held out, nineteenth: row 140 from 5957, a bleed on another's ground is first contact (item 5138)

**Row 140 goes from 1 line whole to 10 of 12** (`score_recording` on run2265, 24,001 states). Leaders, builds,
ammo, deaths, groups, cities, items, goods and world go to 24,001 of 24,001; walls was already whole. Units and
guys agree on 23,994 of 24,001 and first part on 9055 (units ours 570272963, theirs 2717887702; guys 4048876691,
1965749414). As found, the first parting was leaders on 5957, and units, builds and guys on 6433.

**The word.** The leaders range starts at `who` (+0x8), so byte 140 + 4 × k is `treaties[k]`, the met bit
(§38.4). On 5957 (`print_ranges … run2280/map-18 5953 5960`) theirs set record 6's byte 168 (`treaties[7]`) and
record 7's byte 164 (`treaties[6]`), and ours set neither through the take's last state (6207). Seats 6 and 7 are
on teams 2 and 3, at war, and had not met.

**The direction is theirs, and three paths were ruled out first** (`RON_PROBE_5138`, four commits reverted whole):

- **Not the census.** This lobby's `reveal_map` is 1, so step 6's gate is open. Its `ALLY_LOS` half (the step's
  `SEAM`, built and scored) moved nothing. Seats 6 and 7 run `plan_strategy` on 5850 and 5825 and every 200
  frames after, never on 5956.
- **Not the fog.** `check_ever_seen` printed no change to any seat 6 or 7 building's `ever_seen` from 5900 to
  5960. The builds line carries `ever_seen` (+0x62) and agrees through 6432.
- **Not a strike.** `set_attacking` writes the attacker's `visible` and its 0x80 latch, and the units line agrees
  through 6432. `Object::do_damage` ors bit 2, not the met bit.

The met bit's other writers are `Leader::meet`'s callers: `Wall::check_ever_seen`, the console, and
`Unit::process_attrition@005e11a0` at three sites, which ours had never wired (`docs/VISION.md` §6.2).

**The rule.** Past every exemption, `process_attrition`'s peace arm (`:251`), assassin arm (`:283`) and generic
arm under `get_attrition() != 0` (`:315`) each call `Leader::meet(owner, ground)` unless the owner's
`treaties[ground] & 1` is set. Ours now does the same in `Sim::process_attrition`'s refresh, for every
`Outcome::Period` on ground a player owns. The unit is seat 7's Citizen (`TypeIndex` 0x32, `PEASANTS`, land;
index 540, uid 50), at (32651, 20109) on seat 6's ground, at war, on the generic arm with a period of 48.
`RON_DEBUG_MEET` prints `MEET frame 5956 7 6` and no other new meeting before it.

| row 140, 5957 | field | ours before | theirs | ours now |
|---|---|---|---|---|
| leaders record 6 (seat 6) | `treaties[7]` (+0xb0) | 0 | 1 | 1 |
| leaders record 7 (seat 7) | `treaties[6]` (+0xac) | 0 | 1 | 1 |

`print_ranges … run2280/map-18 5953 6207` on the built tree reads **0 ranges differ** over the take's whole
window.

**Tests.** `a_bleed_on_another_player_s_ground_is_first_contact` (sim, `harness_tests.rs`) has four cases. A war
bleed meets on the first refresh, both ways. Unowned ground does not meet. A peace bleed meets. An ally's ground
is exempt and does not meet. `tools/mutate.py` gave the arm a false guard (`frame < 0`): `mutation: held — zsh
exited 101`, the test red at its first case.

**What is not established.** The peace arm meets even inside the war grace, where it returns 0, and ours'
`in_war_grace` is never set. A unit on unowned ground under a non-zero `neutral_attrition` reaches `Leader::meet`
with `ground` −1 (its body on −1 not read); ours does not call it. ~~Units and guys on 9055 are the next word,
and no reading has been done on them.~~ (Answered by §42: an upgrade seats the figure on its point.)

## 42. Parity held out, nineteenth: row 140 from 9055, an upgrade seats the figure on its point (item 5149)

**Row 140 is whole: 24,001 of 24,001 states on all twelve lines** (`score_recording` on run2265). Units and guys
go from 23,994 to 24,001, and the first parting from 9055 to none. The nineteenth reads **5 of 8 whole**
(`NINETEENTH_LINE` (4, 8) → (5, 8)). Item 5146 built the same site for row 132 of the eighteenth (§35.8, a
Senator) and landed first. Its implementation is the tree's; this row is the second game the rule closes.

**The solve** (`tools/adler_solve.py … run2265/map-18 units,guys 9055`): units and guys part with the same
`Δa` 19, and the joint solve places the change inside one record's guys run alone, key (53, 3): seat 4's unit
53, one figure, moment 410 from the record's start. No one-byte or adjacent-pair fit lands in it; a pair of
fields does. The record's guy 0 has `x` at record offset 22 and `y` at 26 (18 bytes of array header, then
`+0x8`'s `type`): `x + 21` and `y − 2`, no carry, give `Δa` 21 − 2 = 19 and moment 22 × 21 − 26 × 2 = 410,
both exactly.

**The unit** (`RON_DEBUG_UNIT=4/53@9040-9070` through the solve walk): seat 4's Galley (`TypeIndex` 341, sea; index
53) under a `MoveTo`, **upgraded to a Carrack (342) on 9055**, hits 210 → 250. A ship's guy 0 chases its point
rather than snapping onto it: on 9054 its body is (2320, 43991) towards (2352, 43990), and on 9055 the frame's
step leaves it at (2328, 43987) towards the unit's point (2349, 43985).

| row 140, 9055 | field | ours before | theirs (solved) | ours now |
|---|---|---|---|---|
| guys, seat 4 unit 53, guy 0 | `x` (+0xc) | 2328 | 2349 | 2349 |
| guys, seat 4 unit 53, guy 0 | `y` (+0x10) | 43987 | 43985 | 43985 |

**The rule.** `Unit::set_type@00612fa0`'s `NORMAL` tail calls `Guy::set_new_location(guy i, x, y, 1)` over the
squad with the unit's point. `Guy::set_new_location@005d86f0` stores the point into `+0xc`/`+0x10` unconditionally,
and off air (`+0x218 != 2`), with `guy_num` under the squad, first moves the occupancy disc with
`CollCheck::move_unit` when the cell changes; `param_3` then copies the point into `last_x`/`last_y`. Ours'
adapter (`units/set_type_adapter.rs`, `seat_guy`) wrote `last` alone (item 4263). Item 5146's `seat_guy(0)` now
writes guy 0's body onto the point and follows with the disc (§35.8); on row 140 it is a ship's body, which
chases its point, that stood elsewhere.

**Tests.** `a_set_type_seats_guy_0_s_body_on_the_unit_s_point` (sim, `cities_tests.rs`): a body left 21 units
behind its point stands on it after the type change, and the disc with it.

**What is not established.** The fit is a pair of fields against two sums, not a dump. The whole game agreeing
from 9055 on is the check that it was the only change. `005d86f0` skips `CollCheck::move_unit` for an air type
(`+0x218 == 2`); the tree's `seat_guy(0)` follows the disc for every domain, and no row has reached that arm.

with `ground` −1 (its body on −1 not read); ours does not call it. Units and guys on 9055 are the next word,
and no reading has been done on them.

## 43. Parity held out, eighteenth: row 132 from 4873, a human's special unit takes think_spellcaster's turn (item 5151)

**The word** (row 132, East Indies, age 8, Huge, eight seats; run2211's sums, run2246's ranges from 3149 to 11845).
`print_ranges … run2246/map-18 4870 4874 --rec units:0 --all`, no take. Who=0 is the lobby's human (`flags 7`).
Its `0/0` is Elite Special Forces (TI 77, land). Through 4872 it holds the same move on both sides. On 4873 ours'
queue is empty and theirs holds one order: `orders.count` 0|1, plus five ranges in theirs alone. Their call sites
name the order: `OrderList::walk_data` (`0x7303be`), `CastOrder::walk_data` (`0x4860c3`..`0x4860df`) and
`PtrArray<Guy>::walk_data` (`0x46df67`). The cast's sixteen bytes read point (24168, 63336) and spell `0x277`,
`COUNTERINTEL` (the export's enum). The ten bytes before them read target `o` 122, who 3, uid 344. On 4874 theirs'
`0/0` reads `mana_burn` 500, `spell_time` 1, `cavarch` `3/122` uid 344, `visible` 8, `unit_masks` `+0x20000`, and
guy 0 `cur_anim` 12, facing the target. World range 8125 (`seen`) gives seat 3's bit (`0x08`) at half-cells
(62..63, 164) and (61..63, 165), under `0/0` itself. Range 8128 (`wcoord_seen`) gives it at cell (31, 82).

**The direction.** Theirs acted; ours made no record. A human's unit, with no draw on the frame: `think_spellcaster`'s
human arm, which throws no coin.

**The rule, first half** (`Unit::think@005f6e40:205`–`219`). Inside the block a human leader enters
(`leader_flags & 4`), a unit without `unit_masks & 0x100` (auto-explore) that `is_special` (`+0x2b8 & 0x10`) runs
`think_spellcaster` on its first idle frame (`idle == 1`) or on its `(o + frame) & 31 == 0` phase; a `1` ends the
think (`LAB_005f761a`). The human arm (`Unit::think_spellcaster@005f27a0`, built by item 971 with the searches of item 4675)
casts Counterintelligence when it is castable and afforded on `find(SEARCH_ALL, range)`'s object. Ours carried the
arm and the searches, and `orders/think.rs` named the call as a SEAM: "not modelled for a human unit here". Built:
the call, between the auto-explore arm and item 4351's `explore_queued` clear, as the listing orders them.

**The rule, second half** (`Unit::do_cast@005ebfe0:536`–`557`). A targeted craft (`+0x1c8 & 0xe`) on another
leader's object that the caster sees (vslot `+0x48`) runs `set_attacking`'s idiom with no treaty writes:
`flags |= 0x80`; then, when `visible` lacks `whom`'s bit, `WorldData::is_seen` at the caster's half-cell
(`div_3_table[coord >> 7]`) for `whom`; the bit goes in, and when `whom` does not see the cell, vslot `+0x164`
(`Unit::update_local_seen`, `vtables.txt`) lights the caster's disc into `whom`'s fog. Ours set the bit alone. Built:
[`attacking_bits`] and [`Sim::update_local_seen_unit`], which [`Sim::set_attacking`] already uses.

**The value diff** (run2246). On 4873, units range 10, `0/0` `orders.count` ours 0 → 1, theirs 1. Theirs' ranges
12 to 16 are now both sides'. On 4874, units range 8 (`mana_burn` 0 → 500, `spell_time` 0 → 1, `cavarch_o` −1 → 122,
`cavarch_who` 0 → 3, `cavarch_uid` 0 → 344, `unit_masks` 4098 → 135170) and range 5 (`visible` 0 → 8). Guys range 6
moves (`cur_anim` 0 → 12, `angle` 1073741824 → 2027552768). World range 8125 moves: bytes 29582, 29583 and 29761 to
29763 go `0x01` → `0x09`. Range 8128 moves: byte 7411 `0x01` → `0x09`. Every one of these is theirs.
`print_ranges … 4872 4900` reads 0 ranges.

**The score.** Row 132 (run2211, 11,846 states): units 4,873 → 5,336; the first parting 4873 → 5322 (units). Every
line moves: guys 4,874 → 5,339, world 4,874 → 5,341, ammo 4,893 → 5,339, builds 4,907 → 5,354 and items 9,162 →
9,293. `repin_held.py --row 132 --write`.

**Tests.** `row_132_s_elite_special_forces_0_0_casts_counterintelligence_on_3_122_on_4872` (rondata,
`held_eighteenth`) asserts the cast on 4873, then the bit and the lit half-cell on 4874. `tools/mutate.py` dropping
the call turns it red (exit 101, "got None"). Dropping the reveal turns it red (exit 101, `(8, 0)` against `(8, 8)`).

**The next word.** 5322, units range 8890, record 53: `unit_masks` ours `0x84000c`, theirs `0x284000c`; theirs
alone holds `0x2000000`. The record is who=2's `2/53`, Assault Marines (TI 122), at (5200, 46628), struck on 5321 by its own seat's `2/56`
(`damage_frame`, `damage_o`, `damage_who`); `print_ranges … run2246/map-18 5318 5322`.

**What is not established.**
- The human block's other two arms in theirs, `field_0x80`'s group test and the idle message, are as item 4351 left
  them. No word has walked `think_spellcaster` returning 1 on a unit with `explore_queued`, which would skip the
  clear.
- `do_cast`'s reveal is built for a unit caster. A building cast that reaches the same block has no word yet.
- The SEAM beside the computer block (`ai_driven` standing for both `leader_flags & 4` and `unit_masks & 0x40000`)
  is unchanged. In theirs, every unit of a human leader without `0x40000` returns at the block's exit; ours returns
  there only under `ai off`, and the tail's arms refuse a human one by one (parked 5151a).

## 44. Parity held out, nineteenth: row 120 from 4852, the script's idle Citizen is on the map and moves in a group of its own (item 5139)

**Row 120's first parting goes from 4852 to 11497** (`score_recording` on run2264, 24,001 states). Units and
groups agree on 4,852 → 11,497 states, guys 5,011 → 11,497, world 5,012 → 11,497 (the four part first on 11497),
builds 5,037 → 11,575, leaders 5,037 → 11,592, cities 5,153 → 11,621, goods 5,334 → 11,686, ammo 8,340 → 13,367,
deaths 10,544 → 16,910, items 5,789 → 23,551; walls stay 24,001. `print_ranges … run2279/map-18 4848 5102` on the
built tree: **0 ranges differ** (thirteen on 4852 on the base). The nineteenth stays 5 of 8 whole.

**The value diff on 4852** (`print_ranges … run2279/map-18 4848 4852 --rec groups:388`, `--rec groups:389`; who 6
is a computer, seat 0 the human):

| record | field | ours (base) | theirs | ours now |
|---|---|---|---|---|
| groups 388 | `list[0]` | 2007 | 2015 | 2015 |
| groups 389 | `list[0]`, `buildings` | 2015, 1 | 13, 0 | 13, 0 |
| groups 389 | `form`, `ox`, `oy`, `form_num` | −1, 0, 0, 0 | 9, 29088, 7392, 1 | as theirs |
| groups 389 | `order_num`, `role`, `speed` | 0, 0, 0 | 1, 262912, 25 | as theirs |
| groups, who 6 | `last_group` | 389 | 388 | 388 |
| units, Citizen `6/13` (slot 377) | `group`, `to`, `orig` | −1, (29112, 7416), −1 | 389, (29088, 7392), (29088, 7392) | as theirs |
| units, Citizen `6/26` (slot 532) | `orders.count`, `orders_x/y` | 1, (29112, 7416) | 0, (32044, 9999) | as theirs |

**The direction: ours made the records.** Backtraces at the group pushes and at who 6's move orders on 4851,
through the solve walk (`RON_ADLER_SOLVE=groups:4852`, probes behind one env guard, reverted whole), name one
script run, `production_ai` → `aibestbuildlibrary.bhs`:

1. The worker top-up, `find_num_idle_unit(who, "Citizen")` counted two idle Citizens, so its sums sent
   `train_unit_at_with_cost` to the second city: ours pushed `[2007]` (the Town) into 388.
2. `assign_idle`'s loop `for (idle = find_idle_citizen(who); idle > -1; …) unit_move_order(who, idle, x, y)`
   took Citizen `6/26`, then `6/13`. Each got a bare `add_move_order` to (29112, 7416), the point 48-snapped,
   and no group.
3. The Scholar's `train_unit_with_cost` pushed `[2015]` (a University) into 389.

`6/26` stands inside unit `6/33` (`inside_up` 33, `inside_up_who` 6) with its group 385 on both sides. Theirs
never clears that group, so its move never ran on 26.

**The rule.** `ScenarioFuncSet::find_idle_citizen@009ead70` and `find_num_idle_unit@009f3390` ask vslot
`+0xbc`, `UnitData::is_on_map@0046ce30`, and vslot `+0xe8`, `UnitData::is_captain`.

- **`is_on_map` is `inside_up < 0`**: a unit aboard a transport is off the map, just as one in a building is.
  Ours' `idle_captain` tested `inside` (a building) alone, so it counted and found the passenger.
- **`unit_move_order@009f71a0` moves the captain through a group of its own.** It takes vslot `+0xe4`,
  `UnitData::get_captain`, then inlines `Unit::clear_orders`, calls `Unit::set_group(-1, 0)` and `Group::add`,
  and makes `Groups::push_group(who, g, 1)`. It moves the slot with `action_move_near(x·192+96, y·192+96, 0,
  QUEUE_NEW, 0, 0, MOVE_TO, 1, −1, −1, 0)`, `ignore_orders` cleared around the call.

With the passenger out of the count, the top-up's sums no longer reach 2007. The University's push takes 388,
and `6/13`'s group takes 389 with `form` 9 and the unsnapped point.

**Built** in `crates/sim/src/ai/ai_host.rs`: `idle_captain` (no `inside`, no `inside_unit`, no `o_up`, no order)
and `unit_move_order` (`top_captain`, `clear_orders`, `set_group(None)`, a one-unit `push_group(…, true)`,
`group_action_move_near`). **Test**: `the_script_s_idle_citizen_is_on_the_map_and_moves_in_a_group_of_its_own`
(sim, `ai/ai_make/tests.rs`).

**What is not established.**
- `find_idle_citizen` skips a unit whose current order answers its vslot `+0x10`. Ours asks `order_type ==
  NONE`, as `find_num_idle_unit` does. The two differ for an order whose `+0x10` is 0; no row has reached one.
- `active_unit_slot@009e3160` admits a unit whose `+8 & 1` is set or whose `o_up` is not negative. Ours keeps
  `valid_unit`.
- `ScenarioData::ignore_orders`, cleared around the move, is not carried; no row sets it.
- The next word is row 120's 11497 (units, groups, guys and world), not read.

## 45. Parity held out, nineteenth: row 120 from 11497, an unlinked army's forming claims the record another army holds on its index (item 5157)

**Row 120 moves 11497 → 23930**, ten lines whole (units and guys part on 23930). Who=5 army 2 lists nobody
on index 0 and counts army 5's record there (item 5158's reader). On its 11496 tick `Army::do_forming@006f43c0`
walks the army's one group slot, claims the record (`+0x8` 5 → 2) and moves it to the muster. Ours' `do_forming`
read the army's own list for its group count (`Army::num_groups`, 0) and ordered nothing. It now reads the counted
record (`Sim::army_record_groups`), as `march_to_target`'s view does. On 11497 groups read `1969407993` both sides
(ours `2402207717` before). The take waits for the claim. A take at the tick's head reached 23930 too, but moved row
132's who=6 army 7 on 5338, where item 5158's packet (run2332) shows the original writing no group (§46).

**The frame.** `print_ranges … run2331/map-18 11493 11497 --rec groups:320`: record 320 (who 5, pool index 0)
agrees on 11494 to 11496, `army` 5, `[79, 105, 106]`, `stamp` 11325, `order_num` 25. On 11497:

| record | field | ours (base) | theirs | ours now |
|---|---|---|---|---|
| groups 320 | `army` | 5 | 2 | 2 |
| groups 320 | `ox`, `oy`, `o_angle` | 61009, 19398, −165478400 | 15571, 36394, −756678656 | as theirs |
| groups 320 | `order_num` | 25 | 26 | 26 |
| groups 320 | `curr_x[1]`, `curr_x[2]` | −12, 11 | 79, −80 | as theirs |
| units 79 (TI 84, slot 1205) | `orders_x`, `orders_y` | 61032, 19416 | 15576, 36408 | as theirs |
| units 79, 105, 106 | `stance` | 1 | 3 | 3 |

**The direction: theirs acted.** `report.py … sites 11495-11497` holds no `Army::` draw: the decision is
draw-free. `RON_DEBUG_ARMIES=11494-11497` on the solve walk (`RON_ADLER_SOLVE=groups:11497`) names two who-5
armies on index 0:

- **Army 5**: status 17, no target, `[5/79 5/105 5/106]`, linked. Its push took index 0 on 11325.
- **Army 2**: status 18, target building `2/2022` at (20064, 37728), its own list empty, unlinked since that push.

11496 is army 2's 256-frame tick: (11496 + (2 + 5·2)·2) mod 256 = 0.

**The rule.** `Army::normalize@006f9b50` counts the record at each listed index and never asks its `army`
(`+0x8`). `Army::remove_group@006f8b50` asks it, but runs only on an empty or building record. So theirs'
army 2 counts army 5's three members as its own: 3 units, 1 captain, 1 standard. Status 18 is `FORMING | MARCHING`.
`do_marching`'s `march_to_target@006f4d80` takes its not-engaged arm: the members stand near (62304, 25440) and
the army's `pos` is (20064, 38496). Then `Army::do_forming@006f43c0` (not engaged) runs `set_stance(3)` (an enemy
target, no hurry, before Gunpowder, no siege). For each listed record with members it writes the army's number into
`+0x8` and orders the record from the muster cell (20, 47), centre (15744, 36480). That write is the `order_num`
step and the `army` 2; theirs' new origin is (15571, 36394).

§39.1 built the same take for a *closed* army's orphan. Here the record is a *linked* army's, and
`army_take_index_record` returned when `pool_army` found one.

**Built** (`crates/sim/src/groups/group/pool.rs`, `state.rs`, `ai/army.rs`, `ai/army/send.rs`,
`checksum/groups.rs`):

- `Sim::army_take_held_at_claim`, from `army_claim_record`: an unlinked army whose own list holds no live member
  on the index takes the populated unit record another army holds there (members and state). **At the claim
  alone.** Taken at every normalize, row 40's army 7/2 moved army 7/6's wagon record on 4478 (row 40 4577 from
  7286). Taken at the tick's head, row 132 parted on 5339.
- `do_forming`'s and `march_to_target`'s group count read `Sim::army_record_groups`.
- The army it came from keeps listing the index, unlinked and empty.
- `GroupState::names` keeps the number `+0x8` still holds until the taker's claim (`army_claim_record`) clears it.
  The groups line prints it, and `Sim::army_of` (`Object::get_army@00649d70`) answers it. The first build
  lacked that second read and parted on 11494 (units 79, 105, 106: `order.type` 2 against 21). The three
  members answered no army after an earlier army-2 normalize; its 128-frame one falls on 11398, though the
  frame of the take was not printed.
- `pool_army` prefers that holder among the index's unlinked armies.

**Tests** (sim, `groups::group::tests`): `an_unlinked_army_s_claim_takes_the_record_another_army_holds` and
`an_unlinked_army_s_forming_claims_and_moves_the_record_it_counts`. `tools/mutate.py`: the take off
(`.filter(|&h| h != slot && false)`, on the tick build), `held — zsh exited 101`, red on "old counts the other
army's member"; `army_of` without the names arm, `held`, red on "the record still names the army it came from";
`FormSim::group_count` back to `num_groups()`, `held — zsh exited 101`, red on "the forming claims the record".

**Row 132 of the eighteenth holds 5158's pin** (6405 on the merged tree); the tick-take's regression is gone.

**The next word, 23930.** Units and guys part on one state, sums `1640348259` against `2702359135` (units). No
take holds it: run2331 ends on 11747, and run2264 holds sums alone.

**What is not established.**
- Ours holds one copy: the army whose tick comes takes the members. Theirs' two armies each count the record,
  and each tick reads it. The take reproduces that only where the two armies' reads do not interleave inside one
  frame.
- A building record, or an index where the taker still holds live members, is not taken.
- `GroupState::names` is cleared by the claim alone. A `Group::kill` or `Group::clear` on a held record goes
  through `emptied` and `clear`, which reset it.

## 46. Parity held out, eighteenth: row 132 from 5339, an army counts and stances the record it shares (item 5158)

**The word** (row 132, East Indies, age 8, Huge, eight seats; run2211's sums, run2246's ranges from 3149 to 11845).
Item 5154 read it. On the tick from 5338 both sides enter on seed `3e7bcfcf`. Theirs spends 234 draws and ours 225.
Theirs' first 11 are `Army::find_target+0x7df < Army::do_transporting+0x2af < Army::process+0x45b`. The stream then
parts on 5339, first at units range 10939 (`2/140` `order.move.pause` 5 ours, 1 theirs).

**The direction.** Theirs acted; ours made no record. Tick 5338 is the army with `army + 2·who = 19`. run2332's
packet at logger frame 5338 (`docs/RUNS.md`) holds who=6's army 7 mustering at (33120, 23904): status `0x1`, city 3,
`num_standard` 1, **group 415, which army 10 lists too**. Army 10 holds 9 units and 2 standard. Ours holds the same
shape: army 6/7 lists nobody, and 6/10's nine members point at the pool slot both armies name (`RON_DEBUG_ARMIES` on
the solve walk). Who=7's army 5, the other phase-19 slot, has no groups, so its recount empties it.

**The rule** (`Army::normalize@006f9b50`, `Army::set_stance@006f8750`; `docs/ARMY.md` §3.3, §6). The original keeps
one record per pool index. An army's recount and its stance read the record its slot names, whatever army that
record's units belong to. `step4.py` runs `Army::process(0)` on army 6/7 on the packet:
1. `Army::set_stance(1)` enters `Group::action_stance` on 415, which stances army 10's members defensive.
2. `normalize+0x10b` writes `num_standard` 3, and `release_mustering` answers 1.
3. `do_mustering+0x76` writes `0x40`, then `do_transporting` → `find_target` draws, and `Army::close` frees the slot.
   `close` halts no group, since 415's `army` names another slot.

This crate keeps a record on each seat. Ours counted army 7's own empty list, read 0 standard and kept mustering.
Built: [`Sim::record_group`] (`groups/group/pool.rs`), the seat holding the index's live members when the army's own list holds none: another
valid army of the leader, else a pushed units group; a pushed group of buildings answers none. `army_normalize_as`
counts it, and its group-removal arm waits until it is empty too. `army_set_stance` stances it.

**The value diff** (run2246). `print_ranges … 5336 5600` read 223 ranges on 5339 on the base (item 5154). With the
recount alone, 12 ranges stayed on 5339, all of them army 10's members: `stance` ours 0, theirs 1, and `flags` 1
against 17 on records 156, 226 and 289 (units range 35199, `6/156`). With the stance as well: **0 ranges differ on
5336..=5600**.

**The score.** Row 132 (run2211, 11,846 states): units 5,339 → 7,383; **the first parting 5339 → 6405 (leaders)**.
Builds 5,354 → 7,388, ammo 5,339 → 7,383, deaths 5,339 → 7,387, groups 5,347 → 7,392, guys 5,339 → 7,383, leaders
5,349 → 6,406, cities 5,407 → 7,402, goods 5,865 → 7,849, world 5,341 → 7,385; items stay 9,293. `repin_held.py --row
132 --write`. The eighteenth stays 6 of 8.

**Tests.** `row_132_s_army_6_7_counts_and_stances_army_6_10_s_shared_group_on_5338` (rondata, `held_eighteenth`)
asserts that army 6/7 closes on the tick from 5338 having counted 3 standard, and that `6/156` is defensive.
`tools/mutate.py` turns it red both ways: the recount off gives `(false, 0)` against `(false, 3)`, and the stance on
the army's own group gives `Aggressive` against `Defensive` (each exit 101).

**What is not established.**
- The other readers of an army's group still read the army's own list: `count`, `use_generals`, the forming, the
  marching and `send_here`. No word on file has had them reach a shared index.
- The record two armies share is the first seat in slot order with a live member. Two armies that both list live
  members on one index have no word yet.
- How two of who=6's armies came to name one index is not walked.

## 47. Parity held out, eighteenth: row 92 from 13756, an assimilation's fix sees the Town it makes (item 5160)

**Row 92's first parting goes from 13756 to 13776** (leaders), on run2209 (East Indies, age 6, 24,001 states); the
score test's numbers are in `docs/journal/2026-12-10-item-5160.md`. `print_ranges … run2327/map-18 13750 14400` on
the built tree reads **0 ranges** on world, builds and guys (17 world ranges on 13756 on the base);
`print_ranges … run2270/map-18 13750 14400` reads leaders whole on 13756 and parting next on 13776.

**The leaf on 13756** (`print_ranges … run2327/map-18 13740 13756 --all` and `run2270`'s leaders): world cells
of region 5 in a strip, (45..53, 21..30), `who` (cell byte 15) and `who2` (byte 16); leaders records 6 and 7
on `reg_terr[5]` (byte 5216 of `who..ally_mask`, `+0x1468`), who=6 ours 140 theirs 144, who=7 ours 17 theirs 13.
On 13755 both sides hold the strip as the old fix left it (cell (52, 28): `who` −2, `who2` 7); on 13756 both
passes write it. **Both acted; the targets differ**:

| cell | `who`, `who2` ours (base) | theirs | ours now |
|---|---|---|---|
| (52, 26) | 7, 7 | 6, 7 | 6, 7 |
| (52, 27) | 7, 7 | 6, 7 | 6, 7 |
| (52, 28) | 7, 6 | 6, 7 | 6, 7 |
| (53, 28) | 7, 7 | 6, 7 | 6, 7 |
| (53, 27) | 7, 7 | 7, 6 | 7, 6 |
| (45, 21) and eleven more | 6, 7 | 6, 6 | 6, 6 |

**The object and the rule.** A probe (behind one env guard, reverted whole) set a fix made on each frame beside
the pass's stored target. The target came from the fix on 13751. A fix made on 13752 gives theirs' values on
every parted cell, and the one source that moved is who=6's city 27 at (33120, 23904): bonuses 10 → 13, limit
68 → 72, steps [4, 2] → [4, 3]. Its building `6/517` went from type 0 (Village) to 1 (Town) on 13751. Both the
fix and the type change are `Sim::assimilate`'s. `City::assimilate@00738e90` sets `race`, calls
`Region::fix_borders@00680f60`, and for a Chinese owner (`has_tribe_bonus(0xe)`, `CHINESE_LARGE_CITIES`) calls
`set_type(0x19f, 0)`. That fix is `fix_all_borders`' loop, the 64 cursors back to 0 and no cell written, and
`compute_reg_territory` reads the cities when the pass reaches a cell. Ours' `sync_territory` computed the whole
target at the fix, before `town_up`. **Built**: `SimAssimilate::fix_borders` marks the call, and `Sim::assimilate`
takes the fix when the steps end. Nothing else in the call moves a source. Test:
`a_chinese_assimilation_s_border_target_is_the_town_s` (sim). Restoring the eager fix through `tools/mutate.py`
turns it red: the source is the Village's (bonuses 0, limit 44), not the Town's (3, 48).

**The next word, 13776, leaders record 6**: `pop` (`+0x95c`, byte 2388) ours 19 theirs 17, and `reg_pop[5]`
(byte 3684) ours 6 theirs 4. A Town's pop value is 3 and a Village's 1. `City::assimilate`'s `set_type` writes no
`pop`, `reg_pop` or `world_pop`, so theirs' running sum keeps the Village's 1. Ours' `Sim::sync_pop_cities`
recounts the live cities at its next writer and reads the Town. ~~Read, not built.~~ Built by item 5163 (§50).

**Not established**: a source that moves between a fix and the pass's reaching its cells across frames, with no
fix of its own. Ours writes the fix's owners there (`docs/ATTRITION.md`, "What restarts the border pass").

## 48. Parity held out, nineteenth: row 40 from 7286 with row 112 whole, a snap writes `last_angle` on the trackless crew too (item 5159)

**The word.** The nineteenth's row 40 from 7286 (§40.2), its build restored (`git revert 025c277c0 77138c83f`).
On the build, row 112 of the eighteenth parts on 11887.

**The direction.** `print_ranges … run2236/map-14 11886 11887 --rec guys:182 --all` on the build: on 11886, record
182 is another unit (the slot is recycled). On 11887, who=7's German Artillery `7/182` (TI 270, `ARTILLERYGERMAN`;
slot 3567, at (28728, 62472)) stands for the first time: `cur_time` 1, `last_time` −1, four figures. Every figure's
`angle` and `des_angle` is 1547173888 on both sides. Theirs prints `last_angle` 1547173888 on all four. Ours prints
it on guy 0 and on guy 2, the one with a track (−96, 144), and prints `INITIAL` (1431655765) on guys 1 and 3, which
have track (0, 0). So the unit is born at 1547173888, not at `0x55555555`. Something snaps its angle after the seat:
the snap reaches every figure in theirs and only the tracked one in ours.

**The rule.** `Guy::set_angle@005d9010` on guy 0 with `param_2` set writes `+0x18` and `+0x1c`. Then,
for every crew figure from the type's `+0x304` (`squad_size`, 1) to the unit's `+0xe8`, it writes `des_angle` and
`des` and recurses `set_angle(crew, des_angle, 1)` and `set_new_location(crew, des, 1)`. A figure's track only adds
an offset to `des`, so the snap reaches tracked and trackless figures alike. Ours' `Sim::crew_des` is that loop
(`crates/sim/src/movement/step.rs`). It skipped every figure with no `follow`. Before §40.2's seat a trackless
figure's `last` was `None`, and the guys line's fallback printed its facing, which is the unit's. Once the seat
wrote `INITIAL` there, nothing replaced it. `crew_des` now writes the snap's angle into the `last` of a trackless
figure from `SQUAD_SIZE` up. Its point is the unit's and is not touched.

**Diff-backed.** On the build with the fix:

- `print_ranges … run2236/map-14 11886 11890`: **0 ranges differ**. Before the fix, 4 differed on 11887: units
  ranges 32488 and 32490, guys 8975 and 8977, `last_angle` ours 1431655765, theirs 1547173888.
- `print_ranges … run2325/map-18 7283 7536`: **0 ranges differ**. On the base, 16 differed on 7286.
- Row 40 (run2260): the first parting goes from **7286 (units, guys) to 8040 (builds)**, and units and guys go from
  9,056 to 9,057 states agreeing. Rows 60, 80 and 100 stay whole.
- Rows 112 and 132 of the eighteenth pass their score test as pinned, so row 112 is whole.

The test `a_snap_writes_last_angle_on_the_trackless_crew_too` was mutated with the arm taken out, and the mutation
held: `guy 1: the snap` failed.

**Not established.** Which call snaps `7/182`'s angle after its birth: an exit's turn, a `come_out`, or a set-type.
The fix needs only the snap's reach, not its caller. The next word is row 40's 8040, `builds`, where the sums part
by Δa 64 over 186,303 bytes. `adler_solve … run2260/map-18 builds 8040` finds three one-byte fits on three records
(2042, 2021, 2058), 234 two-byte fits, and no drop or revert fit. So the solve does not name the record, and no
take holds 8040's ranges.

## 49. Parity held out, nineteenth: row 40 from 8040, a Granary's `eject_pending` for one frame (item 5162)

**The word.** Row 40 (run2260) parts first on 8040, `builds`, Δa 64 over 186,303 bytes (§48). run2336 holds every
line's ranges from 8036 to the original's close on 15333 (`docs/RUNS.md`).

**The value diff.** `print_ranges … run2336/map-18 8037 8040 --all` on the base (`27a32bbf3`): 8037 to 8039 agree. On
8040 one range parts: builds record 2042, who=2's Granary `2/2042` (TI 423, `buildingrules.xml` record 9 at
`0x19e + 9`; at (7584, 43488)), `build_masks` (`+0x60`) ours 4352 (`0x1100`), theirs 20736 (`0x5100`). The bit is
`0x4000`, `eject_pending` (`checksum/builds.rs`'s `build_masks_word`). It is the solve's one-byte fit on record 2042
(`job_counter..demolition[25]` 17 → 81, the high byte of `+0x60`). `8040 8060` reads that range alone: theirs has
cleared the bit by 8041, as `Build::process_ejection@006201e0` does on an empty building's next `process`. **So
theirs acted**: something set `0x4000` on the Granary during frame 8039 (state 8040), after its own `process`, and
ours set nothing.

**The writers.** Two write `+0x60 |= 0x4000` (grepped by offset in the export; `report.py … refs
Object::eject_contents` for the callers):

- `Object::eject_contents@0064cd20`, only when its type argument is −1, the object is on the map, not
  in a scenario's pause and not a hangar. Its twelve call sites: `Unit::think_carry_military` (two),
  `Unit::set_new_location`, `Build::swap_team`, `Wall::update_hits`, `Object::close`, `Object::do_damage` (two:
  the flamethrower arm and the dock-struck-from-the-air arm), `Object::take_damage`, `Leader::blow_up_units`,
  `Group::action_alarm`, `Group::action_eject_all`.
- `Build::check_capture@006276a0`'s last `else`: an eligible building whose `inside_down` (`+0x28`) is not −1.

**What the record rules out.** The Granary's `inside_down` is −1 on both sides on 8039 and 8040, and its `damage`
0 against `construct_hits` 1320. So `update_hits` (it asks `+0x28 ≥ 0`), `action_eject_all` and `close` (they ask
`num_inside > 0`) and `check_capture`'s `else` are out, unless a figure went in and came out inside the frame.
`action_alarm` passes type `0x32`, which never sets the bit. `take_damage`'s ceiling is out. `swap_team` is
out: `who` is 2 on both frames. Within 2,000 of the Granary stand only who=2's own units, and no round on 8039 or
8040 aims at it or lands within 14,000, so `do_damage`'s two arms are unlikely. Theirs' draws on 8039 name nothing
on the Granary.

**Not established.** ~~Which caller set the bit. The candidates left are a garrison that came and went inside the
frame (then `check_capture`, `update_hits` or `close`), `Leader::blow_up_units`, and a unit caller whose `+0xac`
record is the Granary's.~~ Narrowed by item 5165 (§52): a city capture on 8039 hands who=5's `5/2073` to who=1
as `1/2042`, and the Granary's bit is written after `Objects::process_all`, not inside it. run2336b was the `cover=1` twin meant to name it, and its window did not arm (`docs/RUNS.md`).
The next item opens on that twin with `window=` on its own line of `rontrace.cfg`, or on a packet at
`RON_STATE_FRAME=8039` with `--watch` on the Granary's `+0x60`. **Item 5169 (§56): the parted record is who=1's
`1/2042`, not the Granary**. Seven leaders share the number, and the caller is `Build::swap_team`.

## 50. Parity held out, eighteenth: row 92 from 13776, a Chinese Town keeps the Village's pop (item 5163)

**Row 92's first parting moves from 13776 to 15733** (builds, guys, units), on run2209 (East Indies, age 6,
24,001 states). From the score test's print on this branch: leaders agree 13,776 → 15,741, and items agree 23,959
→ 24,001, whole again. The other ten lines do not move. The eighteenth stays 6 of 8 whole. The other numbers are in
`docs/journal/2026-12-10-item-5163.md`.

**The value diff, 13776**, leaders record 6 (who=6, Shi Huangdi, Chinese):

| field | byte | ours (base) | theirs | ours now |
|---|---|---|---|---|
| `pop` (`+0x95c`) | 2388 | 19 | 17 | 17 |
| `reg_pop[5]` (`+0xe62 + 10`) | 3684 | 6 | 4 | 4 |

**Which side acted.** Ours. A probe (behind `RON_PROBE_5163`, reverted whole) printed every change to
`Census::pop` with its caller. In the window, ours' only write is the census sweep's recount
(`ai_census.rs:512`, `plan_strategy` step 8) for who=6 on frame 13775, 17 → 19. Nothing wrote who=6's `pop` on
13751: `Sim::assimilate` runs no `sync_pop_cities`. Theirs wrote nothing either. Its sum has no recount; it is the
running total of five writers.

**The rule.** `City::assimilate@00738e90` makes a Chinese owner's Village a Town with vslot `+0x84`,
`Wall::set_type@00640da0`: `decrement_stats`, `SubObject::set_type@00662450`, `increment_stats`. None of the three
writes `+0x95c`, `+0xe62` or `world_pop`. That was checked by grepping for the offsets, and for the raw addresses
`0xe3acec` and `0xe3b1f2`, which appear only in `City::check_upgrade`. So theirs' sum keeps the Village's 1 for good,
and `City::close@00737550` later takes the Town's 3 off it. **Built**: `Census::pop_unwritten` and
`reg_pop_unwritten` carry the delta that no writer saw. `SimAssimilate::town_up` records it through
`Sim::note_unwritten_pop`, at the city building's cell region below `0x40`, which is the same region `close`
subtracts at. `Sim::sync_leader_pop`'s recount starts from those values. `docs/AI.md`'s `pop` paragraph is amended
in place.

- Test: `a_chinese_assimilation_s_town_keeps_the_village_s_pop` (sim). A Chinese taker assimilates a captured
  Village, and the recount reads (1, 1), not (3, 3). The close then leaves (−2, −2).
- Mutation: `tools/mutate.py --edit crates/sim/src/cities/city_views.rs` turns `note_unwritten_pop` off.
  Result: `mutation: held — zsh exited 101`, with left (3, 3) against right (1, 1).

**The next word, 15733**: units, builds and guys part together. Units range 7435, record 79: who=4's unit
slot 2967 (type 349) at (55032, 29208). Its `unit_masks2` is ours 0, theirs 16, and `recharging` is ours 40,
theirs 0. Its `order.target` reads `ox` ours 2018, theirs 5. Builds record 2018 reads `targeted` ours 1, theirs 0.
Guys record 79 reads `cur_time` ours 0, theirs 39. This is one unit's target: ours aims at building 2018 and
theirs does not.

**Not established.** A dump stood up by `build_sim` carries no unwritten delta. A game that the original played
through such an assimilation before the dump's frame would recount to the live cities, not to the original's sum.
No row stands up past one. `world_pop` is not carried, and no line prints it.

## 52. Parity held out, nineteenth: row 40 from 8040, the Granary's `0x4000` comes after the object walk (item 5165)

**The word.** Row 40 (run2260) parts first on 8040, `builds`, who=2's Granary `2/2042` (TI 423, at (7584, 43488)),
`build_masks` (`+0x60`) ours 4352 (`0x1100`), theirs 20736 (`0x5100`) (§49). No score moved: this is the row's
first act under DECISIONS 134 §9, and it names the term.

**The take.** run2339 (`docs/RUNS.md`): row 40's file to 8043 at `cover=1` with `window=8037-8041` on its own line
of `rontrace.cfg` (the window armed: `report.py … summary` reads `window 8037..8041`), and a packet at
`RON_STATE_FRAME=8039`. `live_session.py` now writes each space-separated `--cover` key on its own line.

**The capture on 8039.** The coverage on 8039 against 8037, 8038, 8040 and 8041 enters 112 functions on that frame
alone, among them `Cities::capture_city`, `City::capture`, `City::find_buildings`, `Build::check_capture`,
`Build::swap_team` and `Wall::swap_team`. `print_ranges … run2336/map-18 8039 8040 --rec builds:-1` names the one
building that changes hands: who=5's `5/2073` (TI 414, city 6, at (36960, 40032)) is gone on 8040 and who=1's
**`1/2042`** stands in its place. The new record's `o` is the Granary's `o`. Ours agrees on that capture: on 8040
the Granary's `build_masks` is the only range that parts. Both sides carry `0x100` (`regen_roads`) on the Granary
from 8040.

**The packet** (`tools/recomp/step4.py` on run2339's `frame-snapshot.bin`, the Granary at `0x15be1684`, `+0x60`
`0x1000` going in; `5/2073` at `0x150ec72c`):

- `Build::process@0061edf0` on `5/2073` is the capture: `check_capture@006276a0` calls `capture_city(1, 6, 5)`
  (hooked: `[esp+4..12]` 1, 6, 5; return 1). It writes `0x4000` on `5/2073` (`eject_contents+0x8a`, then
  `clean_queue+0x39a` keeps it), never on the Granary.
- `Cities::capture_city(1, 6, 5)` alone (this `0xc09960`, `cities`) returns city 4 and does not write the Granary.
- **`Objects::process_all@0065dce0`, the whole walk** (14,471,626 instructions, 621 functions, the capture among
  them) writes the Granary's `+0x60` only from `Wall::process+0x3ff` and `+0x41b`, `0x1000` both times. **Neither
  `0x100` nor `0x4000` is set inside the walk.**
- `Game::do_frame` itself stops at its 19th instruction on an unmapped TEB read, as EMULATOR §8 warns.

**So** the Granary's two bits are written after `Objects::process_all` on tick 8039, by a later phase of the frame.
Ours writes `0x100` there too and not `0x4000`. The candidates among the 8039-only functions are post-walk:
`City::regen_roads`, `Region::fix_borders`, `Armies::update_city`, `Leader::lost_a_city`, `Wall::mask_city`.
Theirs' 0x4000 most likely rides the same pass that sets `0x100`.

**Not established.** ~~The phase and its function. The next word opens on ours' writer of the Granary's
`regen_roads` on 8039 (a `RON_DEBUG_BUILDS=8039-8040` walk, or a probe on the writer), then the original's
function at that phase on run2339's packet with `--watch 0x15be1684+0x60:2`. `Leaders::process_all@006ed2a0` and
`Leaders::end_process_all@006ed070` are the first entries to try.~~ Answered by item 5169 (§56): the parted record
is not the Granary but who=1's `1/2042`, the building the swap made; no later phase writes it.

## 53. Parity held out, eighteenth: row 92 from 15733, a raiding siege ship's `× 5000` is a dock's alone (item 5166)

*Item 5166, Opus 5.5 (`claude-opus-5-5`), worker lane on the client's seat. No take; run2340 was reserved and not
taken. East Indies, age 6, run2209's file; run2270 (units, groups, leaders) and run2327 (world, builds, guys) hold
15733.*

**The units.** `4/79` is who=4's **Battleship** (TI 349, sea, units range 7435's slot 2967), at (55032, 29208), a
captain under the raid stance, its leader a computer. `5/2018` is who=5's **Auto Plant** (TI 429, `flags` 0x17,
`damage` 2090 of 2244, uid 32) at (60288, 28032). `5/5` is who=5's **Citizen** (TI 50, uid 12), walking past at
(58181, 30938) on 15732.

**Which side acted.** Theirs. Both sides fire on the plant through 15732 (`order.target` 2018/32 on both,
`in_range` 1, `recharging` counting 5 → 1). On 15733, the reload's end, ours fires again (`recharging` 40). Theirs
holds a fresh `ATTACK` on `5/5` (`ox`/`uid` 5/12, `new_ord` 1, `in_range` 0) and carries `unit_masks2` 0x10, with no
shot. That is `Unit::fight@005fd4d0`'s captain arm, `LAB_005fddf7`: a captain whose target is a building
re-searches each unrecharged frame (`find_new_target`), and a different find stands with the frozen mark.

**Both sides searched; ours weighed the plant at the ceiling.** A probe (behind `RON_PROBE_5166`, reverted whole)
put ours on the search on 15732. `find_nearby_target` scored `5/5` at value 2123 (score 212, ring 4) and `5/2018` at
100000 (score 3846, ring 7). The plant's terms: `cost × 4` = 480, then `building_class_weight` × 15000 (a military
trainer × 3, a raiding computer siege ship × 5000), then `× dmg` 384, which wraps i32 to −1,530,167,296. The
`v < 0` arm makes that 9,999,999, which is 100000 after `/ 100`.

**The rule.** `compare_target@0064e5c0`'s military-trainer rung takes `× 5000` only when the target type's vslot
`+0x108` answers. Item 3615 built that slot as `is_build_type`, which every building answers. Item 3642 read the
same slot in the arm above as **`ObjectTypeData::is_dock`** (vftable offset 264 in `rise.pdb`'s field list;
`BuildTypeData::is_dock@00472a70` is `is(DOCK, 0)`), but this rung was left as it stood. With `is_dock` the plant is
480 × 3 × 384 = 552,960, value 5530. Its distance term is 4938 / 192 + 1 = 26, so its score is 212, the Citizen's
exactly. `find_nearby_target` takes a new best only on a strictly greater score, so the Citizen, scanned first in
ring 4, stands. On earlier reloads the Citizen was outside `max_dist` (4800), and the plant was the only candidate,
which is why both sides fired at it until 15732.

**Built** (`crates/sim/src/combat/fight/acquire.rs`, `Sim::building_class_weight`): the `× 5000` asks
`build::is_dock` of the target's type.
- Test: `a_raiding_siege_ship_s_five_thousand_is_a_dock_s_alone` (sim). An Auto Plant weighs 1440, a Dock
  7,200,000, and a Dock off the raid stance or without SIEGE weighs 1440.
- Mutation: `tools/mutate.py --edit crates/sim/src/combat/fight/acquire.rs` drops the `is_dock` term.

**The value diff, 15733** (run2270 units, run2327 builds; `print_ranges … 15731 16400` reads 0 ranges on both takes
after the build):

| record | field | ours (base) | theirs | ours now |
|---|---|---|---|---|
| units 79 (`4/79`) | `order.target` `ox`/`uid` | 2018/32 | 5/12 | 5/12 |
| units 79 (`4/79`) | `unit_masks2` | 0 | 16 | 16 |
| units 79 (`4/79`) | `recharging` | 40 | 0 | 0 |
| units 79 (`4/79`) | `in_range`, `ever_in_range`, `new_ord` | 1, 1, 0 | 0, 0, 1 | 0, 0, 1 |
| units 5 (`5/5`) | `targeted` | 0 | 1 | 1 |
| builds 2018 (`5/2018`) | `targeted` | 1 | 0 | 0 |

**The score: row 92's first parting 15733 → 21792 (builds).** Units, guys, ammo, deaths, groups, leaders, cities,
goods and world are whole at 24,001. Builds agrees on 15,741 → 23,123 states. Re-pinned with `repin_held.py --row
92 --write`.

**Not established.** Whether any other rung of the class arm reads a vslot by an old name; only the military
trainer's `+0x108` was checked against the PDB here. The tie is exact (212 against 212), so the Citizen's place
ahead of the plant in the ring walk is what decides it. Ring order is already diff-backed (item 5050), but this
landing does not test it separately.

**The next word, 21792**: builds alone. Builds range 6823, record 2044, is who=4's Village `4/2044` (TI 414, uid
487) at (3936, 62304). Its `up_who` reads ours 2, theirs 3, with `up` −1 on both sides. That is the `who` byte of
a chain pointer whose object neither side holds. The first act is to find each side's last writer of `up_who`
before 21792. **Built by item 5170 (§58)**: `kill_at_tile` takes a double-placed tile's sites in the chain's order,
and row 92 is whole.

## 54. Parity held out, nineteenth: row 120 from 23930, a re-type clears the push's turn (item 5167)

**Row 120 is whole: 23930 → 24001 of 24001 states on every line.** The word was units and guys on 23930: units
`1640348259` ours, `2702359135` theirs, now `2702359135` both (`RON_ADLER_SOLVE=units:23930` on the merged walk).

**The frame.** `print_ranges … run2341/map-18 23926 24000` (RUNS run2341): every state agrees but 23930, where four
ranges part, units 7068 and 7247 and guys 2196 and 2259:

| record | unit | field | ours (base) | theirs | ours now |
|---|---|---|---|---|---|
| units 113, guys 113 | `2/113` (TI 84 → 98, land, at (9133, 48105)) | `guy_flags` | 18 | 16 | 16 |
| units 122, guys 122 | `2/122` (TI 84 → 98, land, at (8640, 48206)) | `guy_flags` | 18 | 16 | 16 |

Both are who=2's Elite Javelineers (TI 84), re-typed to Arquebusiers (TI 98) on 23929. Ours carries `0x2`, the
`Guy::do_turn` bit (`Movement::turned`). The driver's one-byte fit (record 14, `collide_frame..play[52]`) was not
the parting.

**The direction: ours wrote, theirs cleared.** `RON_DEBUG_UNIT` and a probe at `turn_idle` (reverted whole) put a
push on every frame from 23922 to 23929. The pusher is who=2's Trebuchet `2/149` (TI 266, packs), and the
pushes are `Unit::detect_boat_collision`'s idle turn. Every frame before 23930 ends with the bit set on both
sides, so theirs pushes as ours does. Theirs' frame 23929 holds 43 draws from `Guy::init_real < Unit::set_type <
Leader::gain_tech` (`report.py … sites 23928-23930`). The leader's upgrade re-types the two after the units' walk.

**The rule.** `Guy::init_real@005db6b0:161` writes `guy_flags` (`+0x9a`) 0. It then ORs back `0x100`, `8`,
`0x10`, `0x40` and `0x80` from the type and the piece, never `2` (lines 172 to 233). `Unit::set_type@00612fa0`
calls it on every figure: the squad from 0 (line 187) and the crew from the type's `+0x304` (line 201). So a
figure pushed in `Objects::process_all` and re-typed by `gain_tech` later in the frame ends the frame with the bit
clear. Ours' `reinit_guys_begin` dropped the `0x20` mark there (item 3287) and kept `turned`.

**Built** (`crates/sim/src/units/anim.rs`): `Sim::reinit_guys_begin` clears `Movement::turned`. `turned` is read
only by the units and guys lines, so nothing else moves.

**Tests**: `a_set_type_clears_the_push_s_turn` (sim, `cities_tests`); the nineteenth's score (row 120's `moved`
24001 on every line, `NINETEENTH_LINE` (5, 8) → (6, 8)).

**What is not established.**
- A push *after* the re-type, inside one frame, sets the bit again in ours. That is right by the same reading, but
  no state on disk holds one.
- `init_real`'s zero also takes `0x4` (the `CHAR_ATTACK2` step bit, a `SEAM` in `units/anim.rs`) and `0x1`. This
  crate carries neither, so the clear has nothing to reach there.

## 55. Parity held out, eighteenth: row 132 from 6405, a held Supercollider is the space race's own site (item 5168)

**Row 132's first parting moves from 6405 to 7684** (leaders), on run2211 (East Indies, age 8, closed by the original
on 11845). From the score test's print on this branch: units agree 7,383 → 7,745, leaders 6,406 → 7,684, items 9,293
→ 11,824, and every other line moves past 7,684. The eighteenth stays 6 of 8 whole. The other numbers are in
`docs/journal/2026-12-10-item-5168.md`.

**The value diff, 6405**, leaders record 5 (who=5), ours (base) | theirs | ours now. On run2246, `print_ranges`
reads 3 ranges over 6402..6405 on the base and 0 now.

| field | ours (base) | theirs | ours now |
|---|---|---|---|
| `escrow[0]` (`+0x468`) | 31 | 30 | 30 |
| `escrow[3]` (`+0x474`) | 757 | 756 | 756 |
| `bucket[0]` | 728 | 727 | 727 |
| `bucket[3]` | 5838 | 5837 | 5837 |

**Which side acted.** Both sides charge who=5's repair of its own Supercollider (building 288) 1 food and 1 wealth,
through `Unit::do_repair@005ee420` (`docs/CITIES.md` §9.3), at a spacing set by the wonder's price (item 5164).

**The price.** run2342's packet on 6404, under `step4.py`:
- `TypeData::get_cost@00664090` on `0x21d` with the repair's arguments answers **2720**. Ours priced it 2240.
- who=5's four wonder counters are those ours reads: held 2, unbuilt 0, team 4 − 2 + 0.

The difference is the space-race arm. `LeaderData::has_unbuilt_wonder@006da470` answers `has_wonder(t)` before it
looks for a site. So a standing Supercollider is the race's own, and the count is 2 + 2 × (2 + 1) = 8, where ours'
site-only test counted 6.

**Built**: `Sim::wonder_ramp_count` asks `wonders_held` before the site, for its own leader and for its allies.
`docs/COSTS.md`'s "A wonder is ramped by every wonder" is amended in place.

- Test: `a_held_supercollider_prices_the_space_race_as_its_own_site` (sim).
- Mutation: the site-only test, as on the base. Result: `mutation: held — zsh exited 101`.

**The next word, 7684**: 27 ranges, all on leaders record 5 (who=5).
- `collected[0]`, `[1]`, `[2]` and `[5]` are each one higher in theirs.
- Its ledger words part, some by one and some by thousands. Range 752 reads ours 5,440 and theirs 80.

That is a spend in theirs on the tick from 7683, about 5,360 of a good, that ours does not make.

**Not established.** `team_has_unbuilt_wonder`'s half, an ally's held race wonder, is from the listing alone: no row
reaches it. The other wonders' prices on the packet (380 to 1780, and 0 for seven types) were not held against ours.

## 56. Parity held out, nineteenth: row 40 whole, a building made mid-walk is reached only ahead of the cursor (item 5169)

**The word.** Row 40 (run2260) parted first on 8040, `builds` record 2042, `build_masks` ours 4352 (`0x1100`),
theirs 20736 (`0x5100`). §49 and §52 read the record as who=2's Granary `2/2042`. **It is not.** Seven leaders hold
an object numbered 2042, and the builds line prints one record for each under the same number.
`print_ranges … run2336/map-18 8038 8041 --rec builds:2042` (on `68444bb38`) prints all seven. The one that parts on
8040 is the first: **who=1's `1/2042` at (36960, 40032), city 4, `founder` 1, `construct_hits` 1320**, the
building who=5's `5/2073` became on 8039. The Granary `2/2042` reads 4096 (`0x1000`) on both sides on 8038 to 8041.
On 8041 `1/2042` reads 4352 on both sides.

**Ours' writers, by probe** (two env-guarded commits, reverted whole, `RON_PROBE_5169`). On 8039, `Sim::swap_team`
on `5/2073` (alive, an empty building) sets `eject_pending` through `eject_contents`, and `swap_team_copy` hands it
to `1/2042`. `Build::activate`'s `city_regen_roads` (`cities/city.rs`) flags city 32's head `1/2042` with
`0x100`. Then **the building walk reaches `1/2042` on the same frame**, and its head's `process_ejection` finds no
garrison and clears `eject_pending` (`process_building`, `cities/city.rs`). Ours prints `0x1100`.

**Theirs, by the listing and the packet.** `Build::swap_team@00628210` calls `Object::eject_contents(1, -1, 0, 1)`
on the old building. On a `Build` (vslot `+0xbc` answers 1), with every type, on the map, not paused and unable to
carry `AIR`, that sets `+0x60 |= 0x4000` and returns. `Wall::swap_team` copies `+0x60` whole. Item 5165's packet saw the
write on `5/2073` (`eject_contents+0x8a`). `Objects::process_all@0065dce0`'s building band walks **leader by
leader**, `o` from 2000 and then 3000, and reads each leader's count as it goes (`iVar5 < piVar4[-10]`). A
building made for who=1 while the cursor is in who=5's band is behind it, so theirs does not process `1/2042` until
8040's tick, and the bit is in the print. On run2339's packet, the whole tick (`step4.py --entry 6ed2a0 --then
6ed430 --then 732700 --then 6f3b00 --then 65dce0 --then 65db70 --then 6ed070`, 16,131,472 instructions) writes
nothing to the Granary's `+0x60` (`0x15be1684`) but `Wall::process`'s two `0x1000`s. That is consistent: the
Granary never parted.

**The rule, built** (`Sim::tick`'s building walk, `crates/sim/src/core/frame.rs`). A building made during the walk
joins it only when its walk key (`(wall, owner, o)`) sorts after the cursor's, at its sorted place among those
left. Otherwise it waits for the next frame. The base appended every new building to the end of the walk.

| state | record | field | ours (base) | ours (5169) | theirs |
|---|---|---|---|---|---|
| 8040 | builds `1/2042` (who=5's `5/2073` handed to who=1 on 8039) | `build_masks` | `0x1100` | `0x5100` | `0x5100` |

**The score.** Row 40 is whole: every line agrees on all 15,334 states, to the original's own end. Before, the lines
agreed 9,057 (units), 9,056 (builds), 9,065 (deaths), 9,059 (groups and world), 9,058 (leaders), 9,104 (cities) and
9,173 (goods), and ours ended on 11198. `NINETEENTH_SCORES[2].moved` is re-pinned
(`tools/repin_held.py --row 40 --write`), and the nineteenth's line goes (6, 8) → (7, 8) on the tree merged with item 5167's row 120. Rows 60, 80 and 100 score
as pinned on the same run.

**Tests.** `a_city_taken_behind_the_walk_keeps_its_eject_bit_to_the_next_frame` (sim). A city taken by its own
re-test inside the walk keeps `eject_pending` when the captor is a lower leader, and has it cleared that frame when
the captor is higher. `tools/mutate.py` admitting every new building turns it red (`mutation: held`). The held
score test is the end-to-end killer.

**Diff-backed**: the value diff and the score. **Listing-backed**: the band's order and its live count, and
`eject_contents`' deferral on a `Build`.

**Not established.**
- Ours sorts the band by `(wall, owner, o)`, so every leader's buildings come before any leader's walls. Theirs
  walks each leader's buildings and then that leader's walls. A new wall made in a lower leader's building band is
  reached in ours and not in theirs. No window on disk is known to part on it (parked 5169a).
- The unit band's own mid-walk births are untouched here.

## 57. Parity held out, nineteenth: row 0 from 3585, the island search walks the regions by number (item 5140)

**Row 0 moves 3585 → 4526: eleven of twelve lines whole to 24,001, leaders part on 4526.** The word was units and
groups on 3585. Groups `1825702610` ours, `1463485251` theirs; now theirs' on both, and every range agrees from 3584
to 3835 (`print_ranges … run2277/map-18 3584 3835`, 0 ranges).

**The frame.** `print_ranges … run2277/map-18 3581 3585 --rec groups:194` (RUNS run2277). Groups record 194 holds
the building `2007` to 3584. On 3585 both sides re-make it for who=3's unit record 0 (`stamp` 3584, `order_num` 1,
`form_num` 1). The unit is `3/0`, `TypeIndex` 69 (`0x45`, `SCOUT`), land, at (33504, 14304), cell (43, 18).

| record | field | ours (base) | theirs | ours now |
|---|---|---|---|---|
| groups 194 | `ox`, `oy` | 29568, 19584 | 35712, 20352 | 35712, 20352 |
| units 0 | `orders_x`, `orders_y` | 29592, 19608 | 35736, 20376 | 35736, 20376 |
| units 0 | `path.length`, `path.tolerance`, `path.flags` | 7, 0, 4 | 8, 384, 0 | theirs' |

`ox`, `oy` are a cell's centre, `cell × 0x300 + 0x180`: ours cell (38, 25), theirs (46, 26).

**Both sides took the same arm.** Theirs' draws on 3584 (`report.py … sites 3583-3585`, run2277's log) are
`Unit::think_scout+0x436` ×10, `+0x458` ×6 and `+0x941` ×1. There is no `+0x64c` and no `+0xaba`, so neither the
rings (`docs/SCOUT.md` §6, §7) nor the region scan (§11) accepted a cell. The tail asks
`Unit::think_civilian_transport@005f40d0` with `colonise = 0` (`docs/TRANSPORT.md` §7), which draws nothing. The
world line agrees on 3585, so ours drew the same.

**The direction: the tie.** A probe on ours' scan (`RON_PROBE_5140`, reverted whole) printed two best cells at
score 8: `vector_dist(5, 7) × 1` at (38, 25) and `vector_dist(3, 8) × 1` at (46, 26). The scan keeps the first
under a strict `<`. Ours met (38, 25)'s region first. The original walks land slots `1..=0x3f` by **region number**
(`005f4283`). Ours walked them by this crate's region index, the order a loader first met each number. Item 5090
found the same order in `check_borders` (`World::land_regions_by_number`, §28.2). With the band in number order,
the size-381 region precedes the size-142 one and the scout takes (46, 26).

**Built** (`crates/sim/src/units/think/civ_transport.rs`): `SimCivTransport::new` sorts each band by
`World::region_number`. A slot is a position in that order. It equals the number where the numbers have no gap,
and only the order decides a tie. Every slot read goes through `region(slot)`, so `go_here`, `is_coast`,
`coast_here`, `reg_xport` and the coordinate lists follow.

**Tests**: `the_island_search_breaks_a_tie_by_the_original_s_region_number` (sim, `ai::transport::tests`). It has
two one-cell islands at one distance, declared in one order and numbered in the other. `tools/mutate.py` with the
sort removed: `mutation: held — zsh exited 101`, the scout at (11, 2) against (11, 4). Also the nineteenth's score:
row 0's `moved`, agreed 24,001 on every line but leaders, 4526.

**What is not established.**
- ~~Leaders' parting on 4526 has no ranges on disk: run2277 ends at 3835 and run2258 holds sums alone.~~ run2355
  holds them; the leaf is who=3's site sweep, §60.
- `colonise = 1` calls read the same band, so a citizen's tie moves with this as well. No state on disk shows one.
- Where a slot and a number differ (a gap in the original's numbering), nothing in `think_civilian_transport` reads
  the slot as a number. A gap would matter only to a reader that indexes a per-number array by slot.

## 58. Parity held out, eighteenth: row 92 whole, a double-placed tile's sites go in the chain's order (item 5170)

**Row 92 is whole: 21792 → 24,001 of 24,001 states on every line.** East Indies, age 6, run2209. The word was builds
on 21792, record 2044: who=4's Village `4/2044` (TI 414, uid 487) at (3936, 62304), `up_who` ours 2, theirs 3, `up`
−1 on both.

**The direction.** `print_ranges … run2327/map-18 21788 21793 --rec builds:2044` and `--rec builds:2002`, on the base
`cb98fe16d`. Three Village sites stand at (3936, 62304), all unstarted (`myhits` 1200, `construct_hits` 1,
`frame_started` −1). The cell's chain is `2/2002` (head, uid 547), `3/2002` (uid 553), `4/2044` (uid 487, the
bottom). Every field agrees to 21791. On 21792 `2/2002` and `3/2002` are gone on both sides. `4/2044` has `up` −1
on both, and `up_who` 3 theirs, 2 ours. The site that went last left its owner: theirs took `3/2002` last, ours
`2/2002`.

**Ours' writer, by probe** (`6a8da2705`, behind `RON_PROBE_5170`, reverted whole in `18613dcc5`; `git diff
cb98fe16d` empty after). On 21791, `Sim::object_chain_remove` takes `3/2002` first, as the middle link, so `4/2044`
gets `up` 2002 and `up_who` 2 from it. Then it takes `2/2002` as the head, which writes `up` −1 and leaves `up_who`.
Both come from one stack: `Sim::process_unit` → `work` → `do_build` → `do_construct_steps` → `build_start_steps` →
`Sim::wall_start` → `disband_steps` → `close_building_for`. A builder starts who=4's site, and `wall_start`'s
competing-site kill disbands the two above it. The kill collected victims by slot (538, then 541).

**Theirs, by the listing.** `Wall::kill_competing_buildings@0063d3a0` walks the footprint x outer, y inner
(`+0x234`, then `+0x238`). It passes each on-map tile to `Wall::kill_at_tile@0063d440`, which reads the tile's `0x40`.
`kill_at_tile` then loops on `ObjectsData::find_building_placed_at(t, −1, o, who)@00658c80`:
- That function answers the **first** object on the nine cells' chains (`move_x`/`move_y`, each chain from `WData
  +8/+10` down `+0x2c/+0x2e`). The object must be below eight, a building (vslot `+0xc`), not the starter by `(o,
  who)`, and its footprint must cover the tile.
- If the answer's vslot `+0x50`, `WallData::is_started`, is set, the tile's search ends (`return`).
- Otherwise the answer is `Object::disband(1)` and the search runs again.

So the head goes first. `3/2002` becomes the head with `up` −1 and its own `up_who` 2. When it goes, `4/2044` gets
`up` −1 and keeps the `up_who` 3 it already held.

**The rule, built** (`Sim::kill_competing_buildings` and `Sim::building_placed_at_any`,
`crates/sim/src/cities/place.rs`, called from `Sim::wall_start`). The footprint is walked x outer, y inner, on the map. Each tile placed twice asks
[`Sim::buildings_round_tile`]'s chain order for the first live building of any owner below eight, other than the
starter, that covers the tile. The tile also passes `is_built_at` first. A started one ends that tile's search, and
any other is disbanded and the search runs again. The base walked every slot, skipped a started rival rather than
stopping at it, and disbanded after collecting.

| state | record | field | ours (base) | ours (5170) | theirs |
|---|---|---|---|---|---|
| 21792 | builds 2044 (`4/2044`) | `up_who` | 2 | 3 | 3 |

**The score.** Row 92 is whole: every line agrees on all 24,001 states. Before, builds agreed 23,123 and the rest
24,001. `print_ranges … 21788 24000` reads 0 ranges on run2327 (world, builds, guys) and on run2270 (units,
groups, leaders). `EIGHTEENTH_SCORES[4].moved` is re-pinned (`tools/repin_held.py --row 92 --write`). The
eighteenth's line goes (6, 8) → (7, 8).

**Tests** (sim, `cities_tests.rs`):
- `a_started_site_kills_the_sites_over_it_head_first`: three players' Village sites stacked at one point. The
  bottom one starts, both above it go, and it keeps `up_who` 1, the middle site's owner. The mutation answering in
  slot order turns it red.
- `a_started_site_at_the_head_spares_the_sites_below_it`: the head of the stack is started. The unstarted site
  below it survives the bottom-but-one's start. The mutation skipping a started site turns it red.

Both mutations ran through `tools/mutate.py` and read `mutation: held`. The held score test is the end-to-end
killer.

**Diff-backed**: the chain order, by the value diff and the score. **Listing-backed**: the stop at a started site,
the x-outer walk and the `(o, who)` exclusion. No capture parts on any of the three.

**Not established.**
- The stop at a started site is from the listing alone. No window on disk is known to reach a started building
  over a double-placed tile at another site's start.
- `kill_at_tile`'s console-only sound draws from `SoundGlobal::random`, which no state checksum reads; ours draws
  nothing.

## 59. Parity held out, twentieth: residue 10 on the Huge map with eight seats (item 5145)

**The rule** (DECISIONS 179 §4, 181 §6): the row rule's next at the Huge size, residue 10's eight rows, the second
battery's (rows 10, 30, …, 150: five East Indies, two Great Sahara, one Great Lakes by `MAP_STYLE`), again on
`MAP_SIZE` 5 with the nineteenth's recipe (§38): eight seats, the lobby's own and the six nations of item 5100's
Huge lobbies, four teams of two by place (0, 1, 0, 1, 2, 3, 2, 3), to 24,000 with the fifteenth's human. The second
battery played these lobbies at their own size and seats; the original had not played any of them at the Huge size
with eight. Residue 10 has no ninth row while `Start:` counts 164.

**The declaration is item 5145's first commit** (`6b53eecbc`, pushed before any file; no word from Ramon changed
the booked shape): `held_twentieth.rs`, `TWENTIETH_EIGHTS` (the eighteenth's), `HELD_OUT_TWENTIETH` and
`TWENTIETH_HUMANS`, printed by `RON_HELD_OUT_PRINT=20` and held by
`the_twentieth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats` (seen red under `tools/mutate.py` with the
teams `0, 1, 0, 1, 2, 2, 3, 3`: `row 10: the lobby the rule named, seated`). Every row's lobby holds two seats of
its own but **row 110's melee, three** (`TWENTIETH_OWN`): it takes the additions after the first, as the
seventeenth's row 109 did (item 5094), and its draft drops `--seat 20`. Every row builds at 90 by 90 (no New
World) and gives the rule a human; none refuses. The battery `TWENTIETH` is `run2347 + k`, on `BATTERIES`, off
`SPENT`, with its seam walk and an empty `FALLBACK` row; `a_battery_s_rows_are_the_row_rule_s` holds it to residue
10 at the Huge size, and the Huge map's next is residue 5. `repin_held.py` finds its rows by run (`REPLAYED`,
2347 to 2354), as the nineteenth's, and `NEWEST` is the twentieth's table. `ORDINALS` names the twenty-first.

**As found, 4 of 8 whole** (`TWENTIETH_LINE` (0, 0) → (4, 8); runs 2347 to 2354, `docs/RUNS.md`). Each row's first
parting, ours then theirs:

| row | map, start age | run | states | whole | first parting |
|---|---|---|---|---|---|
| 10 | East Indies, 8 | 2347 | 10,027 (closed on 10026) | 1 | units 3535 (368277522, 1515885612) |
| 30 | East Indies, 5 | 2348 | 13,715 (closed on 13714) | 1 | units, builds, guys, world 4958 (units 2403961864, 1555795259) |
| 50 | Great Sahara, 3 | 2349 | 5,416 (closed on 5415) | 12 | none |
| 70 | Great Lakes, 2 | 2350 | 8,565 (closed on 8564) | 12 | none |
| 90 | East Indies, 0 | 2351 | 24,001 | 12 | none |
| 110 | East Indies, 7 | 2352 | 24,001 | 1 | leaders 5080 (4230963841, 1881760472) |
| 130 | East Indies, 8 | 2353 | 5,788 (closed on 5787) | 1 | leaders 524 (210529183, 2380164003) |
| 150 | Great Sahara, 0 | 2354 | 24,001 | 12 | none |

- **Four rows whole as found**, where the eighteenth and the nineteenth each read 1 of 8 on their takes: rows 50 and
  70 to the original's close, rows 90 and 150 to 24,000. Lines 52 of 96; reach 65 % of states, 79 % of the first
  6,001.
- **Row 130 parts earliest**, the leaders line on 524 and builds on 561, an East Indies game at the last age; every
  other parted row agrees on every line to 3534 or later.
- **The game's end** (`GAME_END` (74, 74) → (77, 79), `ENDS` with the five closed rows): rows 10, 50 and 70 end on
  the original's tick, row 10 won by team 3 (`won` 0xa0, victory type 1); row 30 is not over in ours by the
  original's close on 13714; row 130 is over in ours on 5188, early against 5788.
- **The strata** (`AS_FOUND_BY_START_AGE`): first-age (26, 47) → (28, 49), rows 90 and 150 both whole; later-age
  (15, 49) → (17, 55), rows 50 and 70 whole.
- **The takes' length and size.** Run2347 to run2354 ran 14:20 to 17:26 −05:00 on 2026-12-10, one at a time on lane
  1 with a 600 s stall limit, every one `success` at its first launch: no relaunch, no page fault. The first waited
  seven 300 s steps on `away.sh`. The three that ran to 24,000 took 1,712 to 1,841 s. The take directories hold
  18 GiB together by `du`, 341 MiB (run2351) to 4.1 GiB (run2347); the disk read 212 GB free at the first launch,
  190 GB at the last.

**What is not established.** Whether the four parted rows part on one rule or several: no leaf is read before the
last pin (DECISIONS 170 §4). The solves are in item 5145's journal. The seam walk (`held_seams`) was not run, on
5126a's ground: one test over 115,514 states, under the `seam-count` feature no gate builds.

## 60. Parity held out, nineteenth: row 0 whole, the site sweep walks the regions by number (item 5171)

**Row 0 moves 4526 → whole: 24,001 of 24,001 states on all twelve lines.** The word was leaders on 4526, ours
`3661945615`, theirs `1193859897`; now theirs' on both. The nineteenth reads **8 of 8 whole** (`NINETEENTH_LINE`
(7, 8) → (8, 8)).

**The take.** run2355 (`docs/RUNS.md`): row 0's file, every line's ranges from 4522 to 12,000. Every line rather
than three because the take stops at 12,000 (DECISIONS 180 §7 is the rule past it). The driver's solve fitted one
byte, +42 on a zero byte of `who..ally_mask`, on records 2, 4 and 6. None of them is the leaf.

**The frame.** `print_ranges … run2355/map-18 4523 4526`: one range parts, leaders range 436, **record 3** (who=3),
`sites[k]`. A site is `wx, wy, val, reg, dist, rank`; this crate prints `reg` as the original's region number.

| state | slot | ours | theirs |
|---|---|---|---|
| 4525 | the five live sites | (33, 14, 0, 3, 0, 7), (46, 10, 574, 3, 392, 9), (40, 18, 0, 3, 0, 7), (35, 10, 728, 3, 392, 10), (34, 10, 64, 3, 512, 8) | the same |
| 4526 | the new site | **(8, 12, 0, 2, 0, 7)** | **(43, 18, 0, 3, 0, 7)** |

The other three live sites agree on 4526.

**The direction.** Both new sites score 0. Under `compute_sites`' insertion (`docs/AI.md` §2.7), a candidate of
`val` 0 finds no positive slot it may displace and takes the **last empty slot**. Each zero-scoring candidate
overwrites the one before it, so the slot keeps the last zero-scoring cell the sweep visits. Ours visited a region-2
cell last, and theirs a region-3 cell. `Leader::compute_sites@006cc950` walks `Regions`' records by its own number,
0 to 0x3f (`local_10 += 0x88` to `0x2200`), and stores that number as the site's `reg`. Ours walked
`0..region_count()`, a loader's order, in which the original's region 3 comes before its region 2. Item 5090 found
this order in `check_borders` and item 5140 found it in the island search (§57).

**Built** (`crates/sim/src/ai/ai_sites.rs`, `crates/sim/src/world.rs`): `compute_sites` walks
`World::regions_by_number`, every region sorted by `region_number`. Water regions are included, and a water region
has no peasants, so the census skips it. `land_regions_by_number` now filters that list. `print_ranges …
run2355/map-18 4523 12000`: 0 ranges differ, every line. The sums scorer: row 0 agrees 24,001 on every line.

**Tests**: `the_site_sweep_walks_the_regions_by_the_original_s_number` (sim, `ai::ai_sites::tests`). Two 64-cell land
regions are declared in one order and numbered in the other. On a flat world every cell scores 0, so the last
slot must hold a cell of the region numbered last. `tools/mutate.py` with the index walk restored: `mutation: held —
zsh exited 101`. Also the nineteenth's score: row 0's `moved` whole.

**What is not established.**
- Within a region the sweep still visits cells in row-major order, not the region's own coordinate list (the
  seam in `ai_sites.rs`'s header). Here the last zero-scoring cell agrees, so this game does not part on that order.
- The take ends at 12,000. Past it, row 0 rests on the sums alone, which agree on every line to 24,001.

## 61. Parity held out, eighteenth: row 132 from 7684, Global Prosperity lifts every cap (item 5172)

**Row 132's leaders move 7,684 → 7,749, and the first parting 7684 → 7745** (units and groups, where both already
stood), on run2211 (East Indies, age 8, closed by the original on 11845). Items 11,824 → 9,293 and goods 8,306 →
8,233, both past 7745. The eighteenth stays 6 of 8 whole. Re-pinned with `repin_held.py --row 132 --write`.

**The value diff, 7684**, leaders record 5 (who=5, the French), run2246, decoded per good from the `encrypt` block
(`bucket leftover resource_cap over_cap resources support income rate bonus`, in sixteenths). On 7683 every range
agrees; on 7684, ours (base) | theirs, and ours now reads theirs' on every one (`print_ranges … 7680 7684`: 27
ranges on the base).

| field | food | timber | wealth | knowledge | metal | oil |
|---|---|---|---|---|---|---|
| `resource_cap` | 8800 \| 15984 | 9600 \| 15984 | 8800 \| 15984 | 15984 | 8800 \| 15984 | 8800 \| 15984 |
| `resources` | 7360 \| 9200 | 7520 \| 9400 | 10518 \| 13147 | 5200 | 2400 \| 3000 | 7724 \| 9655 |
| `bucket` | 11 \| 12 | 7516 \| 7517 | 8527 \| 8528 | 141 | 197 | 50 \| 51 |

Wealth's `over_cap` 1 | 0, and `collected[0]`, `[1]`, `[2]`, `[5]` one higher in theirs: the same extra unit as the
bucket. **It was no spend.** The booking's "about 5,360" was `leftover`, the accumulator's remainder.

**Which side acted: theirs.** The purchase is on the tick from 7682 on both (food 343 → 10, knowledge 6739 →
140), and the tech lists agree. On the next tick theirs' `Leader::gather` asks `has_preq(VIRTUAL_REALITY_BONUS)`
(`0x2b7`, `TECHBONUSES` row 11, "Raises your Commerce Cap to the maximum allowed, and increases resource
production by $NUMBER0%", `preq0` Global Prosperity, the final `0x245`).
- `Leader::calc_resource_caps@006ce900` writes 999 to each of the seven slots after the clamp (`0x1166 ^ 0x1281`).
- `LeaderData::calc_resource_bonuses@006db030` scales every good but knowledge by `GLOBAL_PROSPERITY` (25 %),
  after Tikal: 10518 × 125 / 100 = 13147.
- `Leader::calc_pop_cap@006dc490:80` sets `pop_cap` to the lobby's limit.

Ours named the rate arm a seam (`resource_bonuses`' comment) and carried neither of the others. `PopBonuses::
virtual_reality` had no writer.

**Built**: `Roles::virtual_reality_preq` (bonus row 11, `load.rs`), `Tuning::global_prosperity` (25, in
`ron_slots`), `Holdings::virtual_reality` off `Sim::holds_virtual_reality_bonus`, read in `assemble`
(`economy::global_prosperity`), in `commerce_cap_slot` after the clamp (set every frame beside the republic
tier), and in `recompute_pop_caps`. `docs/ECONOMY.md` §15.3 is amended in place.

- Tests: `row_132_s_who_5_takes_global_prosperity_s_caps_and_rates_on_7684` (rondata),
  `global_prosperity_lifts_every_cap_and_a_quarter_on_all_but_knowledge` (sim), and the loader's role check in
  `the_tree_files_ages_epochs_and_governments`.
- Mutation: `holds_virtual_reality_bonus` answering false. Result: `mutation: held — zsh exited 101`, 7684's caps
  `[8800, 9600, 8800, 15984, 8800, 8800]`.

**Not established.** The pop-cap arm is from the listing alone: no row's `pop_cap` has parted on it, and who=5's
`pop_cap` agreed on 7684 either way. `has_preq`'s generic loop for a bonus type (`special_preq`, the government
tiers) is read as the role's one `has_tech`; row 11's other two preqs are empty in the shipped file.

**The next word, 7745** (units and groups, where the base already parted). `print_ranges … run2246/map-18 7741
7745` on this tree: 214 ranges, all on 7745. Groups record 195: `num` ours 11, theirs 12, `order_num` 168 | 161;
theirs' list leads with record 199. Units: six of who=3's (`TypeIndex` 104, 63 ×3, 77, 131); the first, record 51
(slot 689, at (49076, 37668)), reads `order.type` ours 2, theirs 12, and `dest_x` 54840 | 49464. Which side acted is
not read.

## 62. The float lists' sweep: every empty `FLOAT_LANDS_*` list names its sweep (item 5161)

**The booking.** `crates/sim/src/data/pivot.rs` holds 100 `FLOAT_LANDS_*` lists (the queue counted 99), 35 of them
`&[]`. An empty list has twice meant a sweep never run (parked 3849c, 5142a). The count is the lists with a sweep
on record, of 35: **23 → 35**.

**The lister.** `every_empty_float_lands_list_names_its_sweep` (`pivot/tests.rs`) reads `pivot.rs`'s own source
and prints each empty named list as `swept` (the variable its every-cell test reads, and the item that ran it) or
`never`. It fails on a `never`, on a `SWEPT_EMPTY` row whose list is gone or no longer empty, and on a variable no
test in the file reads. On the base it printed 23 swept and 12 never, all piece 300's. The 23 are pieces 143,
170, 189, 190, 200, 201, 204 (the gun rows and item 3760's tracers), 207, 223 and 297. Each test was re-run on
this tree with its table on disk under `~/ron-data/lab-experiments/`, and all eleven held on every cell.

**The sweep.** Piece 300, the Advanced Battleship (unit type 350), was taken on run1484's packet (item 3849's).
`get_position.py … entries 300` reads `pos_num` 38 and `+0x92` 1, one restriction. Then `get_position.py … pivot
300 <node> <anim> <time> 1` ran once per row, for the twelve rows item 3849 read: nodes 0, 3, 1, 8, 2 and 9 at
frames 19 to 23 of `CHAR_ATTACK1` and 26 to 31 of `CHAR_ATTACK2`. That is 1,108,992 cells. **40 disagree with the
exact form, all on nodes 0 and 8**, the two the restriction turns on turret 4: 4 on `A11_N0`, 14 on `A11_N8`, 14
on `A12_N0` and 8 on `A12_N8`. Nodes 1, 2, 3 and 9 read one point at every turret step, the release node alone as
`release_point` takes it. They agree on every cell, so their eight lists stay empty, now with a sweep behind them.
`the_original_s_release_agrees_on_every_cell_for_piece_300` (`RON_RELEASE_TABLE_300`, `RON_RELEASE_PRINT=300`)
read 40 cells disagreeing on the base, and none with the four lists written in.

**Mutations** (`tools/mutate.py`, committed tree; each held, exit 101):
- `release_offset_at` ignoring piece 300's lists turns the sweep test red, with the 40 cells.
- Dropping `FLOAT_LANDS_190`'s row turns the lister red ("1 empty lists name no sweep").
- Misspelling its variable turns the lister red ("no test reads").

**Diff-backed.** None: no word names piece 300's release. The sweep is the original's own `get_position` under
unicorn on the original's own packet, and the lists are what it printed.

**The inline rows (item 5176).** `RELEASES` wrote 96 rows as `float_lands: &[]` inline, across 31 pieces, and the
lister held their count at a ceiling. **The count is the inline rows with a sweep on record, of 96: 0 → 96.**
- **The map.** A probe in `release` and `release_node` (one commit, reverted whole) logged each row every
  `the_original_s_*` test read, run with each test's table on disk: 50 tests, all green. It found 89 of the 96 rows
  read by a passing every-cell sweep, and each pairing's table file was checked on disk. Item 5007's sweep reaches
  most of them through `SAME_AS` (pieces 147, 340, 492, 1352, 1576 and 4234 have no other reader).
- **The seven no sweep read** are piece 194's three (the Tank, item 3244) and piece 149's four (the Mongol Nomad,
  item 3581). `get_position.py … entries` on the packets they were read from, run938b's and run1224b's, gives each
  row's two points bit for bit and one restriction (piece 149 is not resident on run1155c's or run1579's, and
  `--init` there stops on an unmapped read). Then `get_position.py … pivot <piece> 0 <anim> <time> 1` ran for each
  row, 646,912 cells, written to `~/ron-data/lab-experiments/2026-12-10-item-5176/sweeps/`.
- **Red first.** `the_original_s_release_agrees_on_every_cell_for_item_5176` (`RON_RELEASE_TABLE_5176`) read 4 cells
  disagreeing on the base: `(274, 288, 74, -168)` on 194's `CHAR_ATTACK1` frame 4, and `(130, 181, -54, 59)`,
  `(167, 180, -79, 15)` and `(257, 180, -15, -79)` on 149's `CHAR_ATTACK3` frame 19. Ours read `x` or `y` one
  lower on each, the float landing on the integer from just below. With the cells written in, it is green, and
  those two rows' lists are no longer empty.
- **The lister** now reads `RELEASES`' inline rows off the source by `(piece, anim, time, node)` and requires each
  to name its sweep in `SWEPT_INLINE` (the variable its test reads, and the item that ran it). It prints "94 of 94
  inline empty rows swept". It fails on a row that names none, on a `SWEPT_INLINE` row whose list is gone or no
  longer empty, and on a variable no test reads. The ceiling is retired.

**Not established.**
- ~~96 rows of `RELEASES` write `float_lands: &[]` inline across 31 pieces. They have no name for the lister to key
  on, so it holds their count as a ceiling that may only fall (parked 5161a).~~ Each names its sweep now, 94 still
  empty and two written in (item 5176, above).
- A row read by several sweeps names one in `SWEPT_INLINE`. The lister checks that the test's variable is read, not
  that the test reads that row: the map behind it is item 5176's probe, which is not kept.


## 63. Parity held out, eighteenth: row 132 from 7745, a dead shooter's army does not charge (item 5173)

**Row 132's first parting moves 7745 → 11116** (leaders), on run2211 (East Indies, age 8, closed by the original on
11845). Units, builds, ammo, deaths, groups, guys, cities, items, goods and world are whole, 11,846 of 11,846. Leaders
move 7,749 → 11,116. Re-pinned with `repin_held.py --row 132 --write`.

**The value diff, 7745**, run2246 (`print_ranges … run2246/map-18 7741 7745 --all`, 214 ranges on the base, all on
7745). Groups record 195 (who=3, army 5), ours (base) | theirs:

| field | base | theirs |
|---|---|---|
| `num`, `form_num` | 11 | 12 |
| `form` | 0 | −1 |
| `order_num` | 168 | 161 |
| `list` | `118 184 160 195 168 218 149 151 182 183 51` | `118 184 160 195 199 168 218 149 151 182 183 51` |

The booking's "theirs' list leads with 199" was a misreading. 199 is fifth, where both sides held it on 7744. Six
members part on the units line. `3/51` (`MECHINFANTRY`, `TypeIndex` 104) reads `order.type` 2 | 12. Its leg to
(49464, 37752) is gone in ours and kept in theirs, over a `GUARD` on `ox 199 whom 3 uid 443`, `dx −432 dy 336`,
post (56136, 39048). `3/149`, `3/151`, `3/182` and `3/183` read 21 | 12 at their guard slot.

**Which side acted: ours.** Theirs' record 195 on 7745 equals 7744's but for `speed`. Both sides held every member
under `[ATTACK_TO legs, GUARD 3/199]` from an earlier `Group::action_siege_attack_to` (§9 of `docs/GROUPS.md`). The
anchor was the MLRS `3/199` (`TypeIndex` 273). Deaths record 33 on 7743 has it dead on 7742 at (56136, 39048), and
both units lines drop it from 7743. The list keeps the number, because `Unit::close` calls no `Group::kill`. A probe
(`RON_PROBE_5173`, reverted whole) backtraced ours' group moves on the tick from 7744 to
`land → splash_strike → do_damage_round → city_reduced → army_charge`: the dead MLRS's rocket lands on city
`5/2078`, the army's target, and brings it to its ceiling.

**The predicate.** `Ammo::do_damage@00678060` strikes as the shooter's own object, `objects[+0x3c][+0x40]`, which
for a dead shooter is the held slot (`docs/COMBAT.md` §59.3). `Object::do_damage@0064a480:1356`–`1373` then charges
when the attacker's `o >= 0`, its leader is a computer, it is siege, its `unit_masks & 0x40000` is set and
`get_army >= 0`. `Object::get_army@00649d70` asks `GroupData::member(o, who, 1)@0070f8f0`. That function's third
argument returns 0 for a slot whose `flags & 1` is clear, and the dead MLRS's is clear: the units line, which walks
`flags & 1` (`docs/CHECKSUM.md` §16), drops it from 7743. So a dead shooter is in no army, and theirs' army 3/5 does not charge. Ours' `army_of`, the twin of `get_army`, tested the
army's list and the group pointer, not the slot.

**Built**: `Sim::army_of` answers `None` for a unit that is not `alive()`, the crate's `flags & 1` as `do_guard`
reads it. Every other caller asks it of a living unit.

- Tests: `row_132_s_army_3_5_does_not_charge_for_its_dead_mlrs_on_7745` (rondata) and `a_dead_member_is_in_no_army`
  (sim).
- Mutation: `army_of` without the liveness test (`tools/mutate.py`, committed tree). Result: `mutation: held — zsh
  exited 101`, the list on 7745 `[118 184 160 195 168 …]` against the pinned `[… 195 199 168 …]`.

**Diff-backed**: groups record 195 and the six members on 7745 (run2246), and the row's eleven whole lines.

**Not established.**
- `get_army` reads `units[who][o]`, the number's latest occupant. A held number that a new unit has taken would
  answer the newcomer's army. Ours answers `None` for the dead unit. No row has parted on that case.
- Which close writer clears the dead MLRS's `flags & 1` is not read. The dump shows the bit clear from 7743.
- `army_charge`'s other caller (`orders/attack.rs`) asks `army_of` of the unit that is attacking, which is alive.

**The next word, 11116** (leaders). run2246's ranges hold no set at 8500, 9800 or 11110–11118, so the word asks a
take. Its leaders checksum reads ours 4041410109 against theirs 2378958760.

## 64. Parity held out, twentieth: row 10 from 3535, a transport carrying citizens swarms a land site as its passenger (item 5180)

**Row 10's first parting moves 3535 → 3994** (units), on run2347 (East Indies, age 8, closed by the original on
10026). Every line parts later: units 3,535 → 3,994, builds 3,544 → 4,024, groups 3,583 → 4,000, guys 3,536 → 3,995,
leaders 3,581 → 4,026, cities 3,658 → 4,158, goods 3,740 → 4,059, world 3,537 → 3,995 (agreeing states). Items'
first parting moves 4237 → 4341, but it agrees on 5,691 states where it agreed on 7,727: the later states that
agreed by chance part now. Re-pinned with `repin_held.py --row 10 --write`. Row 30 is unmoved.

**The value diff, 3535**, run2360 (`print_ranges … run2360/map-18 3534 3535 --rec units:118 --all`). The unit is
who=4's Transport Freighter `4/118` (`TypeIndex` 322, sea; `RON_DEBUG_UNIT`), at (16812, 23100), with
`inside_down` 2. It carries the Citizen `4/2`. On 3534 both sides hold one order, `BUILD_AT` the site `4/2043`
(`ox 2043 whom 4 uid 147`, type 431, unbuilt, at (15744, 24960)), flags 0, with an empty path. Its transit
`EXPLORE_TO` (15288, 24792), cast with the boat on 3426, ended on 3534 where the water stops. On 3535, ours | theirs:

| field | ours | theirs |
|---|---|---|
| `orders.count` | 0 | 2 |
| first order's type | none | 3 (`EXPLORE_TO`) |
| `orders_x`, `orders_y` | (16812, 23100) | (16200, 24792) |
| `dest_angle` | 1073741824 | −1270743040 |
| `unit_masks` | 8650752 | 8651776 (`\| 0x400`) |

Theirs' eight extra ranges are the `EXPLORE_TO` (`AttackToOrder::walk_data`'s `MoveOrder` at `0x482ea1`) and the
`BUILD_AT` behind it (`0x7303ac` type 6, `TargetOrder::walk_data` at `0x47f251`, the same target).

**Which side acted: both, and ours dropped the order.** `Unit::do_build@005eebf0` finds the site out of reach. It
kills the order and re-swarms through a one-member `Group::action_swarm_around@0070fbe0` at `QUEUE_FIRST` (§5.2 of
`docs/ORDERS.md`). Theirs' ring finds (16200, 24792) and queues `[EXPLORE_TO, BUILD_AT]` with the builder's
`0x400`. Ours' ring, asked as the freighter, found no water round an inland site, so nothing was queued.

**The predicate** (`0070fbe0`, the listing `007102d6`–`0071039e`). After the barge arm (§151 of `docs/AI.md`), a
member swarming a site whose `is_wallbuild` (vslot `+0x1c`) answers, whose type's domain (`+0x218`) is **0**, and
whose `ObjectData::count_inside(COUNT_PEASANTS, 0)` is non-zero, takes the type of its `inside_down` passenger:
owner `+0x3e`, index `+0x28`, its own type while the index is negative. The passenger is the chain's head, whether
or not it is a citizen. Both `find_nearby_spot` calls use that type, with the member still `FILTER_NOT_ME`'s pair.

**Built**: `Sim::swarm_seeker_type` (`crates/sim/src/orders/jobs.rs`) takes the land arm, through
`passenger_seeker_type` and `peasants_aboard` over `cargo_chain`. Domain 2 takes neither arm.
`SimSwarm::m_count_inside`, `m_inside` and `unit_type_of` (`crates/sim/src/groups/swarm_around_view.rs`) were
stubs (0, none, `0x7fff`) and now answer from the chain. So a group's `BUILD_AT` or `REPAIR` swarm keeps a boat
carrying citizens out of the scratch group, as the member walk's `BUILD_AT`/`REPAIR` filter does in the original
(a non-citizen with no citizen inside and no Civilian to cast is the scratch group's).

- Test: `a_boat_carrying_a_citizen_swarms_a_land_site_as_its_passenger` (sim). An empty boat and a boat carrying a
  Scout queue nothing toward an inland site. With a Citizen aboard, the boat queues `[EXPLORE_TO` on land,
  `BUILD_AT]` and the `0x400`.
- Mutation: the land arm answering `None` (`tools/mutate.py`, committed tree). Result: `mutation: held — zsh exited
  101`.

**Diff-backed**: the freighter's record on 3535 (run2360; 0 ranges on 3533–3540 on the built tree) and the row's
first partings. The group path's filter change is not diffed by any row.

**Not established.**
- `count_inside` counts `TypeIndex` 0x32 and 0x33. Ours counts `is_peasant` (`Worker::Citizen`), and the two have
  not been compared type by type.
- `is_wallbuild` is taken as true for every building, as the barge arm takes it.

**The next word, 3994** (units). `print_ranges … run2360/map-18 3992 3994` shows 6 ranges, all on units record 295.
That record is who=3's Transport Freighter `3/295` (`TypeIndex` 322, sea), at (38367, 64246). It holds no order
in ours. Theirs holds one, a move to (41880, 54168) (`orders_x/y`; the `MoveOrder` at `0x482ea1`). run2360 holds
the states to 7979.

## 65. Parity held out, twentieth: row 130 from 524, a city ready twice counts its inner upgrade twice (item 5179)

**Row 130's first parting moves 524 → 2549** (world), on run2353 (East Indies, age 8, closed by the original on
5787). Every line moves: leaders 524 → 3,534, builds 561 → 3,544, units 759 → 3,532, guys 760 → 3,533, cities 786 →
3,586, groups 849 → 3,549, goods 898 → 3,636, ammo 1,237 → 3,533, deaths 1,380 → 3,559, items 1,372 → 5,120, world
761 → 2,549; walls stay whole; ours' end 5188 → 5670. Re-pinned with `repin_held.py --row 130 --write`.

**The value diff, 524**, run2359 (`print_ranges … run2359/map-18 522 524`; one range on the base). Leaders record 2
(who=2), `who..ally_mask`, a byte offset `+8` from the struct's (`types.txt`, `LeaderData`):

| byte | field | 523, both | 524 base | 524 theirs | 524 now |
|---|---|---|---|---|---|
| 2388 | `pop` (`+0x95c`) | 2 | 6 | 8 | 8 |
| 3696 | `reg_pop[11]` (`+0xe78`) | 2 | 6 | 8 | 8 |

Every other byte record 2 moves on 524 moves alike on both sides: `senates_built` 0 → 1; `reg_buildings[11]` VILLAGE
2 → 1, METROPOLIS 0 → 1, SENATE (`0x1b6`) 0 → 1; `num_buildings` the same three. who=2's Senate came up in region 11,
and the Village there went to a Metropolis on the same tick. The recount is Village 1 + Metropolis 5 = 6.

**Which side acted: both, and the sum differs.** `City::check_upgrade@00738b20` reads `before = get_pop_value()`
ahead of its `set_type(upgrades_to())`, calls `find_buildings`, and only then adds `get_pop_value() − before` to
`+0x95c`, `world_pop` and `reg_pop[r]`. `City::find_buildings@007384c0:245` ends in `check_upgrade(this)`. The
Senate's kind leaves the Village ready for a Town, and the Town is already ready for a Metropolis. The inner call
adds 3 → 5 (+2) and the outer 1 → 5 (+4), so the sum takes 2 + 6 = 8: the Town's step is counted twice. Ours' repop
recounted the live cities (`sync_leader_pop`).

**Built**: `SimUpgrade` keeps `set`, the pop value under the type the call set, before its `find_buildings`.
`repop` books `now − set` (what the nested calls added past this call's own step) to `Census::pop_unwritten` and its
region twin through `Sim::offset_pop`. That field is item 5163's (§50): the running sum less the recount. The inner
call's `set` is its own `now` and books nothing. `note_unwritten_pop` now delegates to `offset_pop`.

- Tests: `a_city_ready_twice_counts_its_inner_upgrade_twice` (sim): `city_buildings` and `metro_buildings` 4, a
  Village holding four kinds, a fifth finished. Level 3, (`pop`, `reg_pop`) (7, 7), kept by a recount.
- Mutation: `repop` without the `offset_pop` (`tools/mutate.py`, committed tree). Result: `mutation: held — zsh
  exited 101`, (5, 5) against (7, 7).

**Diff-backed**: leaders record 2 on 524 (run2359), and `print_ranges … 522 600` reading 0 ranges on the build.

**Not established.**
- `Build::finished@00628490`'s city arm has the same before-and-after around `find_buildings`. This crate ports no
  queued city type, so it carries no overlap there (`docs/CITIES.md` §12).
- `world_pop` (`Game +0x6cc`) takes the same double count. This crate does not carry it, and no line compares it.

**The next word, 2549** (world). Ten ranges part on 2549. Among them are world cells 6135, 6224 and 6310 to 6313:
byte 20 reads 0x1e, 0x1c and 0x0c ours against 0x9e, 0x9c and 0x8c theirs. Bit 0x80 is set in theirs alone. The
`seen`, `seen2`, `seen3` and `wcoord_seen` layers part round the same cells (`seen3` 0x00 against 0x04,
`wcoord_seen` 0x08 against 0x0c beside the 0x80s). 2547 and 2548 agree on every line. run2359 holds the ranges to
5787.

## 66. Parity held out, twentieth: row 30 from 4958, an attacked city's walk meets a body on the chain (item 5184)

**Row 30's first parting moves 4958 → 6286** (world), on run2348 (East Indies, age 5, the Huge map with eight seats,
closed by the original on 13714). Leaders and cities move to 6376, units, builds, ammo and guys to 6686. Re-pinned with
`repin_held.py --row 30 --write`; row 10 stands at 3535.

**The value diff, 4958** (run2361, item 5181's print): builds record 2049, who 2's slot-2 Air Defense Gun (TI 523),
`x`, `y` (8256, 41088) ours on the base and (14400, 46464) theirs; `city` 1 and 2; `down` 96 and −1. Units record 109
(the builder) `orders_x`, `orders_y` (8136, 41352) and (14136, 46584). With the build the builds line agrees to 6685,
so 2049 stands at (14400, 46464) on both sides.

**Which side acted: ours, by a refusal it did not make.** Both sides score the spiral alike. On run2365's packet
(`RON_STATE_FRAME=4957`, `step4.py --entry 6c8af0` on who 2, hooked at `006e23e7` and `006e25a6`), theirs compares
(10, 56) at 18253, then (18, 60) at 18255 and keeps it, then (10, 53) at 18255. That is item 5181's ours list, tie
included. On the tie theirs goes on past the `score < best` test into the attacked-city walk (`006e2484`–`006e2575`,
item 4492). In the fourth of the nine cells, (11, 52), `get_down` hands it the chain (2, 121), (2, 62), (4, 29). On
(4, 29), `is_enemy` answers yes and the walk leaves at `006e2569` (stride 3, the store skipped). The new best is never
written, so (18, 60) stands.

**The predicate.** The walk reads each link's owner (`+0x2e`, against 7) and `LeaderData::is_enemy@006ebaa0`, then
the link's `+0x2c`/`+0x2e`, and nothing else. Who 4's object 29 on the packet: flags 0 (not live), TI 0xf2, at (8664,
40248), its next link −1. Ours held the same body at health 0, `on_map`, at the same point (a probe, `RON_PROBE_5184`,
reverted whole). Ours' `enemy_object_in_cell` walked every unit by position and skipped it on `alive()`.

**A first build failed.** With `alive()` dropped but the position walk kept, the row parted on **4761**: ours meets a
body with `on_map` that theirs' chain no longer holds. So the build is the chain itself.

**Built**: `Sim::enemy_object_in_cell` walks `Sim::object_chain(cell)`, the whole chain held since item 4098
(`docs/COLLISION.md` §3.2), buildings in their place. A link answers yes when its owner is under 8 and `is_enemy`.

- Test: `an_attacked_city_s_site_keeps_clear_of_an_enemy_body` (sim). A dead enemy on the chain one cell over refuses
  an attacked city's site; the same body taken off the chain (`chain_remove`) does not.
- Mutation: a liveness test back in the chain walk (`tools/mutate.py`, committed tree). Result: `mutation: held —
  zsh exited 101`; the body on the chain refuses nothing.

**Diff-backed**: builds 2049 and units 109 on 4958, and the row's lines to 6285. The chain of (11, 52) and its
refusal are read off one packet (run2365), not a dump.

**Not established.**
- The walk's buildings came from a position test (`b.alive`, `pos.cell()`) and come from the chain now. No row has
  parted on the difference.
- When the original takes a body off the chain is the chain's own writers' question (`docs/COLLISION.md` §3.2). This
  build trusts ours' chain, and 4761 says ours' `on_map` is not it.

**The next word, 6286** (world). run2361 holds every line's ranges to 10295.

## 67. Parity held out, eighteenth: row 132 whole, the Statue of Liberty's free upgrades (item 5183)

**Row 132 is whole: 11,846 of 11,846 on every line** (run2211, East Indies, age 8, closed by the original on 11845).
Leaders move 11,116 → 11,846 and the first parting 11116 → none. Re-pinned with `repin_held.py --row 132 --write`.
The eighteenth reads 8 of 8 whole (`EIGHTEENTH_LINE` (7, 8) → (8, 8)).

**The value diff, 11116**, run2358 (`print_ranges … run2358/map-18 11114 11116 --rec leaders:3`). Leaders record 3,
the base | theirs. Bits are `TypeIndex`; a unit's is `0x32 + TY`, named from `unitrules.xml`:

| field | 11115, both | 11116, base | 11116, theirs |
|---|---|---|---|
| `tech` | — | + 581 | + 581, 288, 290 to 294, 296 to 301, 306, 307 |
| `obs_flags` | — | — | + 295 to 300, 305 |
| `discovered` (`encrypt`, the last word) | 44 | 45 | 47 |

581 is `0x220 + 37`, **Global Prosperity**. Both sides gain it on 11116, so the first act's question has one answer
on both sides. Theirs gains two more types as first gains (`discovered` + 2): the **Advanced Fighter** (301) and the
**Stealth Bomber** (306). Each has `PREQ0` Information Age and `PREQ1` Global Prosperity, and neither is a line's free
unit (`FLAGS` empty). The rest is `gain_tech`'s unit arm for those two (`docs/TECH.md` §13, step 7). Each
predecessor and each type whose `JUMP` chain reaches the new type gets its `tech` and `obs_flags` bits: the Biplane
and Fighter variants (288, 290 to 294), the Jet Fighters (295 to 300), the Strategic Bomber (305) and the Lancaster
(307).

**Which side acted: theirs, in one block of `Leader::gain_tech@006dcb60`.** Steps 11 and 12 hand neither unit, since
neither is a building or a free unit. Of the step-13 blocks, one walks unit types without the free flag:
the Statue of Liberty's (`:2220`–`2257`, behind `has_wonder(0x219)` and `liberty_free_upgrades`, 1 as shipped). Its
predicate:

- every unit type `u` in `BASE_UNITTYPES..0x192` with `has_preq(u)`;
- `UnitTypeData +0x218 == 0` (`domain`, land; the field the Dutch and American `get_cost` arms read, `docs/NATIONS.md`)
  or `+0x40 == 0x1bf` (`where`, the Airbase);
- some prerequisite `q ≥ 0`, grafted when `q` is a unit type (vslot `+0xc`, `TypeData::is_unit_type`), equal to
  `get_graft(t)`;
- `type_eligible(u, 0)`, the only block that asks with `0`, then `gain_tech(u, 0, 0, 0, 1)`.

**It has no `has_tech(u)` test**: an owned candidate is gained again. Its counters skip, and its unit arm runs. Its
twin at `:276` runs only under Conquer the World's semaphore (`semaphore[2] & 2`). `docs/TECH.md` §13's table had
named the field `special_upgrade`. The type record names nothing at `+0x218`, and two arms already ported read it as
the domain. The table is amended.

The loader had never loaded this block. **Built**: `tech::Shape::Liberty` in `TechTree::gain`'s step 13. The loader
pushes a `Gate::Wonder(STATUE_OF_LIBERTY)` rule after the Turks' block, which is its predecessor in the listing; ours'
block order is not the listing's elsewhere (the French and range blocks). The candidates are the land units and
the Airbase's units below `0x192`. The Helicopter line is made at the Airbase and is included.

- Tests: `the_statue_of_liberty_hands_a_unit_its_gained_prerequisite_opens` (sim) and
  `the_wonder_gated_free_tech_blocks_are_loaded` (rondata, the install: 301, 306, 310 and the MLRS in, a ship and
  every type past `0x192` out). The row's own test is `the_eighteenth_held_out_games_score_as_pinned_rows_112_and_132`.
- Mutation: the `Shape::Liberty` match answering `false` (`tools/mutate.py`, the committed tree), scored by the row's
  test. Result: `mutation: held — zsh exited 101`, row 132 back at leaders 11,116, first parting 11116 with the base's
  sums (ours 4041410109, theirs 2378958760).

**Diff-backed**: leaders record 3 on 11116 (run2358) and the row's twelve whole lines to 11,846. **Reading alone**:
the domain arm (no land unit's prerequisite is a tech gained here), the graft of a unit prerequisite, and
`type_eligible`'s `0`. Every row the free-rule fold walks passes through them, and the batteries stand at their pins
(the lane gate).

**Not established.**
- That who 3 holds the Statue is read from the fix, not from a print. `LeaderData::has_wonder(0x219)` is not dumped.
  Ours' `PlayerTech::wonders` holds it on 11116, or the rule would not fire.
- `Build::activate@00623e20`'s Liberty arm (lines 1863–1882), which runs on the Statue's finish, is still unbuilt
  (`docs/TECH.md`, what is not established).
- The order of ours' step-13 blocks against the listing's is one reading. Only a gain that two blocks both answer
  could show a difference.

## 68. Parity held out, twentieth: row 10 from 3994, a soldier boat whose army has no target sails to its region's first cell (item 5185)

**Row 10's first parting moves 3994 → 7233** on run2347 (East Indies, age 8, closed by the original on 10026). Six
lines now part together on 7233. Units 3,994 → 7,233, builds 4,024 → 7,233, ammo 4,503 → 7,233, deaths 4,525 → 7,239,
groups 4,000 → 7,234, guys 3,995 → 7,233, leaders 4,026 → 7,233, cities 4,158 → 7,246, goods 4,059 → 9,630, world
3,995 → 7,233 (agreeing states). **Items are whole**: 10,027 of 10,027, where they agreed on 5,691. Re-pinned with
`repin_held.py --row 10 --write`. Row 30 is unmoved. The twentieth stays 5 of 8 whole.

**The value diff, 3994**, run2360 (`print_ranges … run2360/map-18 3992 3994`, on the base 6 ranges, all units record
295). The unit is who=3's Transport Freighter `3/295` (`TypeIndex` 322, sea; `RON_DEBUG_UNIT`), at (38367, 64246).
It carries one rider, `3/73` (`TypeIndex` 273), a captain of army 1 (group 11). That army's region is 16 and its
target is gone. The freighter's path ended on 3993 at (38376, 64248). On 3994, ours | theirs:

| field | ours (base) | theirs |
|---|---|---|
| `orders.count` | 0 | 1 |
| the order | none | `MOVE_TO` (41880, 54168) |

**Which side acted: theirs, and ours refused.** Theirs' coverage on 3993 enters `Unit::think_carry` and
`Unit::think_carry_military@005f3260`: the attack-carrier arm (`docs/AI.md` §235). Ours entered the same arm,
`Sim::think_carry_army`, and met the crate's own SEAM there: "an army with no live target walks to its region's
centre; this crate carries no region centre, and answers `false`". The boat was not beside region 16, so ours
queued nothing.

**The arm** (`think_carry_military@005f3260`, the decompile's tail at `LAB_005f363e`'s entries). When the target is
not alive, the cell is read through `regions.list[r] + 0x7c`, and that pointer is read once: `(*p, p[1])`. `Region
+0x7c` is the data of the region's `Array<TCoordData>` (`+0x6c`, count `+0x70`; `docs/MAPGEN.md`), so the "centre"
is **`coords[0]`**, the first cell `Regions::rebuild_coords@0067f800`'s row-major sweep lists. Then, when the
owner's leader marks the region (`LeaderData +0xa68`, a short per region, `& 4`), the owner's cities are walked: each
live city (`flags & 1`) in the region replaces the cell with its own, and the first with `flags & 2` ends the walk.
So the city is the **last** live one in the region, unless one with `flags & 2` comes first. The cell's middle,
`cell × 0x300 + 0x180`, is snapped to 48. Theirs' (41880, 54168) is cell (54, 70): region 16's first cell, unmarked.

**Built**: `Sim::think_carry_army` (`crates/sim/src/ai/transport.rs`) no longer refuses before the steps. The
steps' own nine-cell shore test is the original's, and it made the crate's `carry_ashore` redundant, so that is
deleted. `SimCarryMil::region_centre` answers `World::region_coord(r, 0)`, and `region_marked` answers the census's
`strategy[r] & 4` (`crates/sim/src/units/think/carry_mil.rs`). The leaders line checksums that cell. The SEAM that
stays: an army with no region, or a region with no cell. There the original reads past its table, and ours answers
`false` (`seam!("carry_army_no_region")`).

- Test: `a_soldier_boat_whose_army_has_no_target_sails_to_its_region_s_first_cell` (sim). An army with no region
  answers no. A region whose first row-major cell is (2, 4) takes (2 × 768 + 408, 4 × 768 + 408). Its cities change
  nothing while the region is unmarked. Marked `4`, the boat takes the last of its two cities there, (6, 6), not
  the city of another region.
- Mutation: the arm put back to the SEAM's refusal (`.is_none_or(|_| true)`, `tools/mutate.py`, committed tree).
  Result: `mutation: held — zsh exited 101`.

**Diff-backed**: the freighter's record on 3994 (run2360; `print_ranges … 3992 3996` reads 0 ranges on the built
tree) and the row's first partings. **Reading only**: the `& 4` city walk. No captured boat has reached it.

**Not established.**
- An army whose region is `-1`: the original reads `regions.list[-1]`, and ours refuses.
- A target index with a negative table (`+0x34 < 0`). In the original it reads the shore loop's last cell. Ours'
  army view always answers a non-negative table, as before.

**The next word, 7233** (units, builds, ammo, guys, leaders, world). `print_ranges … run2360/map-18 7230 7233` reads
432 ranges, all on 7233. In the builds line, ours still holds queued jobs part-done where theirs' queues are empty:
record 2013 (`job_counter` 5600 | 0), 2039 (2000 | 0), 2050 (19800 | 0; the next job's type 350 | 330) and 2055
(19300 | 0; `up_who` 4 | 7). The original alone holds new units' ranges. Units part on `cur_anim` and `end_time`
across seven players, and ammo on landings and splines. In theirs' trace, 7232 holds `Leader::plan_strategy` →
`production_ai` → `make_stuff` → `make_this` → `produce_building` draws (19), five `Guy::init_real` births, and one
`Build::finished` → `Build::train` → `Unit::come_out`. run2360 holds the states to 7979, so no take is needed.

## 69. Parity held out, twentieth: row 130 from 2549, a pulled-back ship relights its disc (item 5186)

**Row 130's first parting moves 2549 → 3532** (units), on run2353 (East Indies, age 8, closed by the original on
5787). One line moves: world 2,549 → 3,542. The other lines stand where §65 left them (units 3,532, builds 3,544,
leaders 3,534); ours' end stays 5670. Re-pinned with `repin_held.py --row 130 --write`.

**The value diff, 2549**, run2359 (`print_ranges … run2359/map-18 2547 2549 --all`; ten ranges on the base). World
section 5, `cell` byte 20 (`was_seen`, `WData +0x14`), and the fog planes round the same cells:

| range | cells | ours | theirs | ours now |
|---|---|---|---|---|
| `cell` byte 20 | 6135, 6224 | 0x1e | 0x9e | 0x9e |
| `cell` byte 20 | 6310, 6311 | 0x1c | 0x9c | 0x9c |
| `cell` byte 20 | 6312, 6313 | 0x0c | 0x8c | 0x8c |
| `seen` | 30 fog cells, (21..32, 130..141) | e.g. 0x04 | 0x84 | 0x84 |
| `seen2` | 21 fog cells | e.g. 0x1e | 0x9e | 0x9e |
| `seen3` | 22 fog cells | 0x00 | 0x04 | 0x04 |
| `wcoord_seen` | 6135, 6136, 6224, 6225, 6310 to 6314 | e.g. 0x04 | 0x84 | 0x84 |

Two players' bits part. who 7's `0x80` reaches `seen`, `seen2`, `wcoord_seen` and `was_seen`, never `seen3`: the
shape of `World::set_seen2(…, mask, 0)`. who 2's `0x04` reaches `seen` and `seen3`: its own disc through
`World::set_seen` with the `seen3` cutoff. Every parted fog cell sits 7.6 to 8 fog cells from (24, 133), on the rim
of one disc.

**The object.** The units line agrees on 2549 on both sides, so no object's state differs; the throw does. No
object holds `infiltrated` on either side (the Informer's `set_seen2` arm in `Object::update_seen`). who 2's Missile
Cruiser `2/39` (TI 330, sea, `mylos` 17, `visible` `0x80`) stands at fog (24, 133) on 2549. On 2548 it stood at
(9096, 50904), stopped; on 2549 it is at (9325, 51346), 498 units off at a step speed of 87, `stopped` 1 → 0, and
its move order's path is new. Fog (23, 132) → (24, 133).

**Which side acted: theirs lit, ours moved alike and lit nothing.** `Unit::find_path@005fb910` opens on
`UnitData::invalid_loc` of the unit's own tile; when it refuses, `UnitType::find_nearby_spot` and then
`set_new_location(spot, 1, 0)` (`:74`). Inside that, a half-cell change calls vslot `+0x174`, `Object::update_seen`,
with `param_3 == 0`, so 0 (`005f8d20:144`): the whole disc, with the `seen3` cutoff for who 2, and since
`visible != 0` its `+0x164`, `Unit::update_local_seen@0060e410`, which writes `set_seen2(…, (char)visible, 0)` over
`circle_radius[type +0x234]` points. Ours' `relocate` (`SimFindPath`, `orders/moving.rs`) called
`set_new_location` and no reveal; this crate keeps the reveal with the caller (`Sim::moved_to`).

**Built**: `relocate` calls `moved_to(u, here, false)` after the move, the whole disc (`docs/VISION.md` §6).

- Tests: `a_pulled_back_unit_relights_its_visible_disc_where_it_lands` (sim): a unit with `visible` who 1's bit on a
  three-tile pond is pulled back across a half-cell, and who 1's bit is on the spot it lands on.
- Mutation: `relocate` without the `moved_to` (`tools/mutate.py`, committed tree). Result: `mutation: held — zsh
  exited 101`, red on that test.

**Diff-backed**: the world line on 2549 (run2359), and `print_ranges … 2547 2700` reading 0 ranges on the build.

**Not established.**
- `resolve_unit_collision`'s snap passes `param_3 = 1` as well (`005f9d30:465`), so its half-cell crossing is the
  whole disc in the original; ours throws the ring (`movement/collide.rs`). No row parts on it (parked 5186a).
- Why `2/39`'s own tile refused it on 2549 is not read; the units line agrees on both sides.

**The next word, 3532** (units). 3530 and 3531 agree on every line. On 3532 eight ranges part, all units record 92:
who 3's Caravan `3/92` (TI 59, slot 954) at (40277, 57798). `orders.count` 2 ours, 3 theirs; theirs puts an order
of type 14 at the head, where ours' head is type 1 (`orders_x`, `orders_y` (35256, 53112) ours, (40277, 57798)
theirs, the Caravan's own point). Five ranges stand in the original alone (call sites 0x4860c3, 0x4860d1, 0x4860df,
0x7303ac, 0x7303be). run2359 holds the ranges to 5787.

## 70. Parity held out, twentieth: row 30 from 6286, a city that finishes keeps the disk its site laid (item 5188)

**Row 30's first parting moves 6286 → 7138** (groups and units; ammo and guys 7139, world 7141, builds and leaders
7146, cities 7147, deaths 7160, goods 7234), on run2348 (East Indies, age 5, the Huge map with eight seats, closed by
the original on 13714). **Items are whole**, 13,715 of 13,715, where they agreed on 7,236. Re-pinned with
`repin_held.py --row 30 --write`.

**The value diff, 6286** (run2361, `print_ranges … item5145-row030-24000.rcx run2361/map-18 6283 6286 --all`): one
range parts, the world line's section 6 `mask` (`TData.mask`, two bytes a tile, 360 × 360 tiles). 46 bytes, every
one a high byte: bit `0x100`, `CITY_RADIUS`, set in ours and clear in theirs, on tiles (256, 196) to (266, 212),
cells (64, 49) to (66, 53). On 6285 the two masks agree. From 6285 to 6286 **theirs' mask does not change at all**,
and ours adds the 46 tiles and nothing else.

**Which side acted: ours.** On 6286 who 1's city `1/2044` (type 414, at (47712, 40032), tile (248, 208)) finishes on
both sides: `flags` 35 → 39 and `city` −1 → 2. The 46 tiles are inside its disk (the nearest 13.7 tiles from its
centre, radius about 20), but they were clear on 6285 on both sides. The site's disk was laid when it started, and an
earlier unmask cleared a lens out of it that no re-lay restored. The lens is bounded by an arc on the east, a
neighbouring city's rim. Ours' `Sim::activate` city arm called `mask_city(c, true)` after `init_city` and laid the
disk again. That set the lens.

**The predicate.** `Wall::mask_city@0063e310` is a plain disk (`even_circle_radius[r]` tiles, `| 0x100` or
`& 0xfeff`, gated on the building's `flags & 0x20`). It has two callers in the export: `BuildType::mask_me@006312a0:253`
and `Leader::gain_tech@006dcb60:1350` (the Civic arm, ours' `civic_epoch_sweep`). `Build::activate@00623e20`'s city
arm goes from `Cities::init_city` to `City::find_buildings` (`:482`). Neither `init_city`, `City::init` nor
`Wall::activate@0063e4b0` reaches `mask_me`. `City::find_buildings@007384c0` calls `mask_me(0)` only on another
player's building it takes over, and `City::check_upgrade@00738b20` calls `mask_me(1)` only behind
`ready_to_upgrade`. `activate`'s one `mask_me` is the head's Chinese arm (`:146`): `set_type(0x19f)`, then
`Wall::mask_me(1, REGEN_NONE)`.

**Built.**
- `Sim::activate`'s city arm masks nothing. The disk is the site's, from `Wall::start`'s `mask_me`.
- `SimHead::mask_me`, the Chinese arm's `Wall::mask_me(1, REGEN_NONE)`, was a no-op that leaned on the removed
  `mask_city`. It is now `Sim::mask_building(b, true)`: the Town's footprint, and its disk at
  `LeaderData::get_radius` of the new type, because the building has no city record yet. `mask_building` lays no
  road on the mask, which is what `REGEN_NONE` does.
- Test: `a_finished_city_keeps_the_disk_its_site_laid` (sim). A site's disk is laid when the site starts. A tile
  cleared out of it stays clear when the city finishes.

**Diff-backed**: the world line through 7140, and the 46 tiles on 6286 on both sides. That theirs' activation lays
no disk is read off the export's callers of `mask_city`, and the dump agrees: theirs' mask is the same on 6285 and
6286.

**Not established.**
- Which unmask cleared the lens before 6285. Both sides agree on it, so it parts nothing.
- The Chinese arm's `mask_me` is built from the reading alone. No row has a Chinese city founded since this build.

**A named regression: `GAME_END` (78, 79) → (77, 79).** Row 30 was over on its tick, 13715, won by team 3 (§66).
That end came on a game parted from 6286. With the parting at 7138, ours is not over by the original's close on
13714 (`ENDS`, run2348: (160, 95, 1, 5) → (0, 0, −1, −1)). The row's walk from 7138 is the next word's.

**The next word, 7138** (groups and units). run2361 holds every line's ranges to 10295.

## 71. Parity held out, twentieth: row 10 from 7233, Artificial Intelligence trains every unit in five frames (item 5187)

**Row 10 is whole**: run2347 (East Indies, age 8, closed by the original on 10026) agrees on all twelve lines for
10,027 of 10,027 states. From item 5185's tree: units, builds, ammo, guys, leaders and world 7,233 → 10,027, groups
7,234, deaths 7,239, cities 7,246, goods 9,630 → 10,027. Re-pinned with `repin_held.py --row 10 --write`. Row 30
holds its pin. The twentieth goes from 5 of 8 whole to 6 of 8.

**The value diff, 7233**, run2360 (`print_ranges … run2360/map-18 7232 7233`, on the base 432 ranges). All four
parted builds records are who=7's. Their head entries climbed 100 a frame on both sides and agreed through 7232. On
7233 theirs' heads are gone and ours' are not:

| record | head type | `job_counter` on 7232, both | ours on 7233 | theirs on 7233 |
|---|---|---|---|---|
| 2013 | 330 | 5500 | 5600, `queued` 1 | 0, `queued` 0 |
| 2039 | 50 | 1900 | 2000, `queued` 1 | 0, `queued` 0 |
| 2050 | 350 | 19700 | 19800, `queued` 3 | the next entry (330) at 0, `queued` 2 |
| 2055 | 350 | 19200 | 19300, `queued` 3 | the next at 0, `queued` 2 |

Records 2050 and 2055 hold the same type and finish at different counters, so no fixed `train_time` explains them.
who=7's `LeaderData` parts only on counts: `units_built`, `num_units` of types 50, 330 and 350 (+1, +1, +2), their
`num_queued` (−1, −1, −2) and `last_unit_finished`. No tech bit parts. Ours ran on, 19900 and 20000 on 7234 and 7235,
under targets of 10,920 (type 330), 12,600 (type 50) and 21,000 (type 350).

**Which side acted: theirs, and ours had no arm.** `Build::do_queue@0061e410` finishes an entry when `train_time ≤
job_counter`. `ObjectData::train_time@006508c0`'s train block ends with one return: when the type is of the Spy line
and the leader holds the Kremlin, **or when `LeaderData::has_preq(INSTANT_UNIT_BONUS)`**, it returns `ACCEL_TRAIN × 5
− 1` (499) from the whole function. `INSTANT_UNIT_BONUS` is `TypeIndex` 0x2b8, the thirteenth `TECHBONUSES` row of
`rules.xml`, "Units are produced instantly". Its one prerequisite is **Artificial Intelligence**. 499 is below every
head's counter, so all four finish on the tick. Theirs' 7232 draws show the gain: a `Leader::gain_tech` sound between
the births. A probe behind `RON_PROBE_5187` (three commits, reverted whole) walked ours to 7233. Ours' who=7 gains
Artificial Intelligence (tree id 581) on the same tick, through a research entry finishing in the queue loop
(`Sim::advance_slot_with` → `Sim::gain_tech`). No who=7 queue held that entry when the frame began, so it was queued
and finished inside the tick. Ours carried the Kremlin half of the return (item 3527) and left this half a SEAM.

**Built**: `tech::Roles::instant_unit_preqs`, loaded from bonus row 0x2b8 (`rondata::load`), and
`Sim::instant_units_held`, every prerequisite held, as `has_preq` asks. `Sim::unit_train_target` returns
`ACCEL_TRAIN × 5 − 1` for a trained unit (the availability bit set) of a leader holding it. The return sits after the
national tail, so the Chinese citizen's earlier `return 1` still wins there. A research job never reaches the block.
The SEAM comment in `Sim::train_tail` is gone.

- Test: `artificial_intelligence_trains_every_unit_in_five_frames` (sim). Two trained units take their time
  (14,400) until the leader holds Artificial Intelligence, then 499. Another seat does not hold it, and a research
  job keeps its time.
- Mutation: the return's `if` made `false && …` (`tools/mutate.py`, committed tree); its result is in item 5187's
  journal.

**Diff-backed**: the four heads' finish on 7232 and every line after it (`print_ranges … 7230 7236` reads 0 ranges on
the built tree; the row whole). **Reading only**: the arm's place after the Chinese citizen's `return 1`. No captured
Chinese leader has held Artificial Intelligence.

**Not established.**
- The research entry ours finishes for who=7 on 7232 was not named: the queue print at the frame's start holds none.
  The tech lands on the same tick on both sides, which is all this row reads.
- Which queue in theirs finished Artificial Intelligence. Theirs' `gain_tech` caller is beyond the trace's frame
  chain (a broken `ebp`).

## 72. Parity held out, twentieth: row 130 from 3532, a caravan's shore test asks with the base barge (item 5189)

**Row 130's first parting moves 3532 → 4579** (units), on run2353 (East Indies, age 8, closed by the original on
5787). Every line moves: units 3,532 → 4,579, builds 3,544 → 4,602, ammo 3,533 → 4,590, deaths 3,559 → 4,591,
groups 3,549 → 4,607, guys 3,533 → 4,590, leaders 3,534 → 4,609, cities 3,586 → 4,673, items 5,120 → 5,738, goods
3,636 → 4,982, world 3,542 → 4,591 (agreeing states); walls stay whole. Ours now plays to the original's close
(ours' end 5670 → none). Re-pinned with `repin_held.py --row 130 --write`. The twentieth stays 5 of 8 whole.

**The value diff, 3532**, run2359 (`print_ranges … 3530 3532`; eight ranges on the base, all units record 92).
The unit is who 3's Caravan `3/92` (`TypeIndex` 59, land, slot 954) at (40277, 57798). On 3531 both sides hold
three orders, a `CAST_SPELL` (type 14, spell `0x28a`, the transport) at the head, in front of a move (type 1) to
(35256, 53112) and a type-15 order. On 3532, ours | theirs:

| field | ours (base) | theirs | ours now |
|---|---|---|---|
| `orders.count` | 2 | 3 | 3 |
| head `order.type` | 1 | 14 | 14 |
| the cast's `paid` | (killed) | 1 | 1 |
| `orders_x`, `orders_y` | (35256, 53112) | (40277, 57798) | (40277, 57798) |
| `dest_angle` | −504233984 | −529727488 | −529727488 |

**Which side acted: ours killed the cast, theirs paid and kept it.** The cast came from the shore step on 3530
(`Unit::set_new_location` answered 0 at (40258, 57780) in theirs' trace; both sides queued it, and 3531 agrees).
On 3531 `Unit::do_cast@005ebfe0` runs it. On its first frame it asks `UnitType::find_nearby_spot` of
`unittypes[0x140]` within `unit_board_distance` (`005ebfe0`, `:240`–`:246`; the operand is `+0x500`, so the type
is `TRANSPORTBARGE` itself) and kills the order when that answers non-zero, which is no spot
(`find_nearby_spot@0061de70` returns `!found`). Ours' `board_spot_blocked` (`spells/do_cast_view.rs`) asked with
`transport_type_for(u)`: the leader's upgraded barge, or for a caravan the upgraded `MERCHANTFLEET`. That is
`cast_transport@00670db0`'s choice of the boat it builds, not this test's. A probe on 3531 (reverted whole) read,
for slot 954: the fleet (unit type 269) finds no spot, and the base barge (270) finds (40008, 57288). So theirs
passes the test, pays, steps the clock (`JOB_TIME` 0), casts, and `cast_transport` finds no water for the fleet and
does nothing. `0x28a` is not killed at `do_cast`'s tail, so the cast stays at the head, paid, the clock at 0. In
the probe's last lines (3460 to 3531, seventeen casters), two other caravans cast (who 4's slot 1032 on 3482, who
1's slot 496 on 3525). Each found a spot with both types, so the test's answer was the same; the spot itself is
not used. Every other caster's upgraded barge (272) and base barge found the same spot.

`docs/TRANSPORT.md` §6.1 step 3 already read `unittypes[TRANSPORTBARGE]`. The code had not followed it.

**Built**: `board_spot_blocked` asks with the base `TRANSPORTBARGE` unit type, whatever the caster.

- Test: `a_caravan_s_shore_test_asks_with_the_base_barge_not_its_fleet` (sim, `ai/transport/tests.rs`). The
  caravan's fleet type is blocked at every spot in reach by the caster's own disc, and the barge is not. The cast
  stays at the head, paid, `spell_time` 0, no boat built, two orders.
- Mutation: the test asked of `transport_type_for(u)` again (`tools/mutate.py`, committed tree). Result: `mutation:
  held — zsh exited 101`, red on that test.

**Diff-backed**: units record 92 on 3532 (run2359), and `print_ranges … 3530 3800` reading 0 ranges on the build.
**Reading only**: what `cast_transport` does with no fleet spot (no boat, and a console message ours does not
keep). The record shows it on 3532: the caravan is not inside a boat and the cast is still at its head.

**Not established.**
- What the caravan does on the frames after, holding a paid cast that never casts. Each frame `do_cast` re-enters
  at `spell_time` 0. No row has parted on it yet.
- ~~Why the original's two takes of this file part on 4579 (below). run2353 is the scored take; run2359 the ranges
  take (`cover=1`, `RNG_FROM=520`).~~ Which take is the game: run2359's, by a third take (item 5191, below). Why
  run2353 parted is still not established (item 5191's journal, 5191a).

**The next word, 4579** (units), **and it is the original against itself.** `print_ranges … run2359/map-18 4580
5787` reads 0 ranges on the build, and 3530 to 4579 read 0 as well: ours agrees with run2359's record on every
line to the original's close. The score reads run2353's sums, and those part from run2359's own sums on the set
of frame 4578 (state 4579): the units line, run2353 196748257, run2359 1963139553 (ours 1963139553). Every other
line of that set is equal in both takes. The two takes agree on every set before 4578 (`cmpsums`, a job-dir
script, over both `rontrace.log.sums`). ~~Which take is the game is not established.~~ Answered below (item 5191).
Scored against run2359, row 130 is whole.

**Which take is the original's: run2359's, two takes of three (item 5191, 2026-12-11).** run2377 replays the file
on run2353's own line: the same file, the same tracer source and defines (`RON_AUTOSTART RON_REPLAY
RON_CHECKSUMS`, no ranges), `cover=1`, `callwin=0-24000`, `37 !ffwd 27`, `24000 !quit` (`docs/RUNS.md`, run2377).
Its sums equal run2359's on all 23,156 sets the two share, to frame 5788, and part from run2353's on frame 4578's
set. So the settings run2353 and run2359 differ in (fast-forward, call window, the ranges hook) are not what parts
them: run2353 is the odd take on its own line. On that set, by take:

| take | settings | units sum, frame 4578's set | part 3's second word | the original closes on |
|---|---|---|---|---|
| run2353 (the score's take to item 5191) | `ffwd 27`, `callwin 0-24000`, no ranges | 196748257 | 3694141196 | 5787 |
| run2359 | `ffwd 7`, `callwin 0-5788`, ranges from 520 | 1963139553 | 1165565196 | (cut at 5788) |
| run2377 | run2353's | 1963139553 | 1165565196 | 5847 |
| ours | | 1963139553 | | over on 5848 |

The two takes past 4578 are two games: by the close every line but walls has parted between run2353 and run2359.
The units sums differ by `0x200` in their low half on frame 4578's set; the parted unit is not named, because
run2353 keeps no ranges.

**The score is re-pointed, not re-read**: `TWENTIETH.runs` names run2377 for row 130 (`held_twentieth.rs`), `last`
5787 → 5847, and `found` stands as scored against run2353 (DECISIONS 144 §2). The score test reads every line
whole on all 5,848 states (`moved`: units 4,579 → 5,848, every line 5,848 of 5,848; re-pinned with `repin_held.py
--row 130 --write`, whose twentieth's runs now hold 2377). The twentieth reads **6 of 8 whole**
(`TWENTIETH_LINE` (5, 8) → (6, 8)). The game's end: ours is over on 5848, the original's tick (`GAME_END` (77, 79)
→ (78, 79), `ENDS` run2353 → run2377, `(0, 1, -1, 0)`).

**Diff-backed**: run2377's and run2359's sums against each other, and ours against run2377 on every line to the
close. **Not established**: why run2353 parted. The tracer and executable are the same (DLL source `1981dc6f…`;
the built DLL's bytes differ from take to take, so a build artifact is not ruled out by hash), the lane was the
same (pool lane 1) and the paces differed (4.9 frames a second at 60 s in run2353, 9.9 in run2377). A fourth take
or a ranges take of run2353's line would say whether a take parts this way again.

## 73. Parity held out, twenty-first: residue 5 on the Huge map with eight seats (item 5178)

**The rule** (DECISIONS 179 §4, 182 §3): the row rule's next at the Huge size, residue 5's eight rows, the third
battery's (rows 5, 25, …, 145: three Great Sahara, two Great Lakes, two East Indies, one Himalayas by `MAP_STYLE`),
again on `MAP_SIZE` 5 with the nineteenth's recipe (§38): eight seats, the lobby's own and the six nations of item
5100's Huge lobbies, four teams of two by place (0, 1, 0, 1, 2, 3, 2, 3), to 24,000 with the fifteenth's human. The
third battery played these lobbies on the small map with two seats; the original had not played any of them at the
Huge size with eight. Residue 5 has no ninth row while `Start:` counts 164.

**The declaration is item 5178's first commit** (`711dc6f1d`, pushed before any file; no word from Ramon changed
the booked shape): `held_twenty_first.rs`, `TWENTY_FIRST_EIGHTS` (the eighteenth's), `HELD_OUT_TWENTY_FIRST` and
`TWENTY_FIRST_HUMANS`, printed by `RON_HELD_OUT_PRINT=21` and held by
`the_twenty_first_rows_are_the_rule_s_on_the_huge_map_with_eight_seats` (seen red under `tools/mutate.py` with the
teams `0, 1, 0, 1, 2, 2, 3, 3`: `row 5: the lobby the rule named, seated`). Every row's lobby holds two seats of its
own (`TWENTY_FIRST_OWN`) and takes all six additions; every row builds at 90 by 90 (no New World) and gives the rule
a human; none refuses. Row 5 seats two Americans (Lincoln, Washington) and row 125 two French (Napoleon, Louis XIV).
The battery `TWENTY_FIRST` is `run2366 + k`, on `BATTERIES`, off `SPENT`, with its seam walk and an empty
`FALLBACK` row; `a_battery_s_rows_are_the_row_rule_s` holds it to residue 5 at the Huge size, and the Huge map's
next is residue 15. `repin_held.py` finds its rows by run (`REPLAYED`, 2366 to 2373), and `NEWEST` is the
twenty-first's table. `ORDINALS` names the twenty-second.

**As found, 4 of 8 whole** (`TWENTY_FIRST_LINE` (0, 0) → (4, 8); runs 2366 to 2373, `docs/RUNS.md`; scored on the
trunk of the hour, `52de9aaf5`, and again after the next update). Each row's first parting, ours then theirs:

| row | map, start age | run | states | whole | first parting |
|---|---|---|---|---|---|
| 5 | Great Lakes, 0 | 2366 | 8,503 (closed on 8502) | 12 | none |
| 25 | Himalayas, 0 | 2367 | 24,001 | 12 | none |
| 45 | Great Sahara, 1 | 2368 | 24,001 | 1 | units, guys 5313 (units 184379706, 3467863494) |
| 65 | Great Sahara, 4 | 2369 | 14,511 (closed on 14510) | 1 | units, groups 6583 (units 668473630, 165604442) |
| 85 | Great Lakes, 5 | 2370 | 13,333 (closed on 13332) | 1 | leaders 2560 (2269725595, 1900823244); builds 2561 |
| 105 | East Indies, 6 | 2371 | 17,338 (closed on 17337) | 1 | units, ammo, guys 6485 (units 500588264, 4215561886) |
| 125 | East Indies, 0 | 2372 | 24,001 | 12 | none |
| 145 | Great Sahara, 0 | 2373 | 6,877 (closed on 6876) | 12 | none |

- **Four rows whole as found**, as the twentieth read: rows 5 and 145 to the original's close, rows 25 and 125 to
  24,000. **The strata split clean**: every first-age row is whole and every later-age row parts. Lines 52 of 96;
  reach 63 % of states, 91 % of the first 6,001.
- **Row 85 parts earliest**, the leaders line on 2560 and builds on 2561, a Great Lakes game from the fifth age;
  every other parted row agrees on every line to 5312 or later.
- **The game's end** (`GAME_END` (77, 79) → (79, 84) as pinned, (78, 79) → (80, 84) on the merged tree past item
  5191's run2377; `ENDS` with the five closed rows): rows 5 and 145 end on the
  original's tick, the human defeated; row 65 is not over in ours by the original's close on 14510; row 85 is over
  in ours on 9909, early against 13333; row 105 on 16015, early against 17338, won by team 3 (`won` 0xa0, victory
  type 1).
- **The strata** (`AS_FOUND_BY_START_AGE`): first-age (28, 49) → (32, 53), rows 5, 25, 125 and 145, all whole;
  later-age (17, 55) → (17, 59), rows 45, 65, 85 and 105, none whole.
- **The takes' length and size.** Run2366 to run2373 ran 05:44 to 08:41 −05:00 on 2026-12-11, one at a time on lane
  1 with a 600 s stall limit, every one `success`, no page fault; run2371 relaunched once, an exit before frame
  zero after 11.5 s. The three that ran to 24,000 took 1,720 to 2,043 s. The take directories hold 15 GiB together
  by `du`, 168 MiB (run2373) to 3.6 GiB (run2368, run2371); the disk read 177 GB free at the first launch, 164 GB
  at the last.

**What is not established.** Whether the four parted rows part on one rule or several: no leaf is read before the
last pin (DECISIONS 170 §4). The solves are in item 5178's journal. The seam walk (`held_seams`) was not run, on
5126a's ground.

## 74. Parity held out, twentieth: row 30 from 7138, the step-away sweeps with nocoll (item 5190)

**Row 30's first parting moves 7138 → 9769** (units, builds, ammo and guys; groups 9771, world 9774, leaders 9777,
deaths 9786, cities 9789, goods 9935), on run2348 (East Indies, age 5). Items stay whole, 13,715 of 13,715.
Re-pinned with `repin_held.py --row 30 --write`.

**The value diff, 7138** (run2361, `print_ranges … item5145-row030-24000.rcx run2361/map-18 7135 7138 --all`):
7135 to 7137 agree on every line. On 7138, 18 ranges part, every one on who 7's Flamethrower `7/81` (TypeIndex 131,
land; unit slot 1160, at (45600, 10534), `z` 55) or on the groups it moved between. Units record 81: `orders_x`,
`orders_y` (47112, 10440) ours and (45600, 10534) theirs, `dest_angle` 1034813440 and −2053111808, `group` 450 and
469, `path.length` 1 and 0. The order: ours holds one `MOVE_TO` (1) to (47112, 10440). Theirs holds one `ATTACK`
(10). Read by position, theirs' ranges are count 1, type 10, node 0, and the target (`o` 2, who 6, uid 311). Groups:
ours empties 469, takes slot 2 (450, building `7/2043`'s group, open because `get_open_slot` takes a building group)
for the Flamethrower, and zeroes the emptied last slot 451's `ox`/`oy` (`push_equals_last`). `last_group` is 450
in ours and 451 in theirs. Theirs changes none of the three groups.

**Which side acted: both, differently.** On 7137 the sea unit `6/2` (TypeIndex 348, at (40968, 10776), on an
`ATTACK` on `7/81`) strikes the Flamethrower on both sides: `damage` 13 → 19, `damage_who` 6, `damage_o` 2. Theirs
answers it with `add_attack_order` on the ship. Ours' answer was `Sim::step_away_from_sea`: a probe's backtrace on
ours' `push_group` reads `target_opportunity` → `target_opportunity_in` → `step_away_from_sea` → `push_group`.

**The predicate.** `Unit::target_opportunity@005fffc0:417`–`:452` steps a responder with no order away from a sea
attacker when its `max_range` is below the attacker's, the attacker is sea, it is land, and `find_attack_pos(this,
o, who, 1, &x, &y, 1)` returns 0. The seven-argument thunk `@00602e60` passes its last argument through as
`find_attack_pos@00601280`'s `param_8`. That function hands `param_8` to one place, the unit target's
`UnitType::find_nearby_spot` (`:362`–`:366`), as its `param_12`. `find_nearby_spot@0061de70` jumps a passable
candidate (land: not water, `0x30 != 0x20`) to `LAB_0061e334`, and there `param_12 != 0` accepts it with no
`find_collision` (`:179`). The mandatory fallback's sweep (`:904`) passes 0. Of `find_attack_pos`'s callers only
`target_opportunity` passes 1 here; `Unit::fight` (`:533`, `:1059`) and `check_target_path` (`:147`) pass 0, and
`Unit::do_attack` (`:93`, `:101`) retries with 1 after a 0. `param_3` (1 here) makes the sweep's filter
`FILTER_CAN_COLLIDE` (5) where 0 makes it `FILTER_NOT_ME` (3) (`:266`), and `Coll::Pairwise` takes both on one path.
Ours' `find_attack_pos` carried no `nocoll` and swept pairwise.

**The measurement.** A probe on ours' sweep on 7137 (centre the ship, radii 1728 to 1920, step 96, no region): pairwise
finds none, `nocoll` finds (42888, 10680). The far arm (`local_2c`, the ship more than `(range + 8)` tiles off) takes
the sweep's spot unconditionally. So theirs' call returns 1, the step-away does not fire, and the tail adds the
attack.

**Built.**
- `Sim::find_attack_pos_nocoll` (`crates/sim/src/combat/attack_pos.rs`): `find_attack_pos` with `param_8` set. It
  reaches `chase_spot`'s sweep alone, through `find_nearby_spot_in_region_coll` (`crates/sim/src/orders/moving.rs`),
  as `Coll::None`.
- `Sim::step_away_from_sea` asks it.
- Test: `the_step_away_s_sweep_takes_an_occupied_shore_spot` (sim). The ship's one shore within the sweep is held by
  blockers with their bits seated: pairwise finds nothing, `nocoll` takes the shore, and the hit is answered with an
  `ATTACK`. Mutation: the step-away asking the plain `find_attack_pos` fails it (the unit steps away, `MOVE_TO` to
  (24600, 20376)); `tools/mutate.py`, `mutation: held — zsh exited 101`.

**Diff-backed**: every line through 9768 on row 30, and the Flamethrower's `ATTACK` on 7138. The probe's sweep numbers
are ours' own. That theirs' sweep found a spot is inferred from the dump (no step-away, the attack) and the listing;
no packet read it.

**Not established.**
- `Unit::do_attack`'s retry with `nocoll` after a 0 (`:101`) is not checked against ours' `do_attack`.
- `FILTER_CAN_COLLIDE` and `FILTER_NOT_ME` are taken as one path (`Coll::Pairwise`'s own reading); no capture separates
  them.

**`GAME_END` (78, 79) → (79, 79)** on the merged tree (item 5191's row 130 took it from (77, 79) first), item 5188's named regression mended: row 30 parts on 9769 and is over on its
tick again, 13715, won by team 3 as theirs (`ENDS`, run2348: (0, 0, −1, −1) → (160, 95, 1, 5); the lane gate's
`GAME END row 30 run2348 last 13714 … over Some(13715) won 0xa0 defeated 0x5f victory_type 1 defeat_type 5`). Like
item 5184's, that end comes on a game parted before it, from 9769.

~~**The next word, 9769** (units, builds, ammo, guys). run2361's ranges end at 10295, so the next word's widening is on
disk.~~ Answered by §75 (item 5192): a building's range test is the slot's.

## 75. Parity held out, twentieth: row 30 from 9769, a building's range test is the slot's (item 5192)

**Row 30's first parting moves 9769 → 10203** (units and guys; ammo 11820, world 11821, builds and groups 11825,
leaders and cities 11826, deaths 11835, goods 13334), on run2348 (East Indies, age 5). Items stay whole, 13,715 of
13,715. Re-pinned with `repin_held.py --row 30 --write`.

**The value diff, 9769** (run2361, `print_ranges … item5145-row030-24000.rcx run2361/map-18 9766 9769 --all`):
9766 to 9768 agree on every line. On 9769, 31 ranges part. The first is a building: who 2's Fortress `2/2088`
(TypeIndex 445, `BASE_BUILDTYPES` 414 + 31; at (31968, 42144)) reads `flags` 23 in ours and 151 in theirs (the
`0x80` latch), `recharging` 0 and 15, `attack_ox` −1 and 2094, `attack_whom` −1 and 3. On 9768 both sides hold
`attack_ox` 2094, `attack_whom` 3, `recharging` 0 and `flags` 151. Theirs prints 198 ammo ranges to ours' 195: a
round born at slot 6 (`launch` (32093, 42084), `land` (34186, 40505)) shifts every later record by one. The rest are
`end_time`/`cur_anim` on six guys of who 3, 6 and 8, the draws the round's spent in theirs.

**The target** is who 3's Refinery `3/2094` (TypeIndex 426, at (34464, 40416)), unfinished (`flags` 19, no `4`),
`construct_hits` 137 and `damage` 142 on both sides on 9768 and 9769, `targeted` 0 → 1 on both.

**Which side acted: theirs.** Theirs' Fortress fired. Ours' dropped its target and fired nothing.

**Ours' arm.** A probe in `building_do_attack` (env-guarded, committed and reverted whole) on the tick from 9768:
`find_nearby_target` finds `3/2094` again, `valid_target` true, `is_in_range_struck` true, `is_in_range` false,
`active` false. The out-of-range arm cleared the target. `is_in_range` asks [`Sim::active`], which wants health left
(`137 − 142 < 0`).

**The listing.** `Build::do_attack@006228f0:119` (`622b33`) asks `ObjectData::is_in_range@00648d70`, the
five-argument thunk that passes the attacker's own position into `006486b0` with `param_6` 0. `006486b0`'s head
tests the target's `flags & 1` and, for a unit, `is_on_map` (vslot `+0xbc`). It asks no health. So a standing site
past its hit points is in range, as `valid_target_const` already takes it as a target (item 4833).

**Built.** `building_do_attack`'s out-of-range arm asks `is_in_range_struck`
(`crates/sim/src/combat/fight/projectiles.rs`). Test: `a_building_fires_at_a_standing_site_past_its_hit_points`
(sim, `air/flak_tests.rs`). A Stockade holds an ordered target on a site at health −5. The slot's test keeps it,
and one round leaves. Mutation: asking `is_in_range` there clears the target (`left: None`); `tools/mutate.py`,
`mutation: held — zsh exited 101`.

**After.** `print_ranges … 9766 10295` reads 58 ranges, none before 10203. On 10203 who 7's unit slot 4200 (record
200, TypeIndex 269) stands at (38280, 25416, z 57) in ours and (38220, 25252, z 66) in theirs, and holds there
through 10231.

**Diff-backed**: every line through 10202 on row 30, and the Fortress's round on 9769. That the health term is the
only difference between the two range tests on this call is read from ours' probe and the listing.

**Not established.**
- The other callers of the health-gated [`Sim::is_in_range`] are not checked against the listing here. The `SEAM` on
  `is_in_range_struck` (parked 2051) still stands: made `struck` everywhere, the coverage pair parts at 3142.
- `Build::process`'s near-sighting gate (`61eec4`) still asks `is_in_range`. No row has parted there.

~~**The next word, 10203** (units, guys). run2361's ranges end at 10295, so the next word's widening is on disk.~~ Answered by item 5193, §76.

## 76. Parity held out, twentieth: row 30 from 10203, a crew figure whose track is dropped keeps its point (item 5193)

**Row 30's first parting moves 10203 → 11819** (units; guys 11820, ammo 11820, world 11821, builds and groups 11825,
leaders and cities 11826, deaths 11835, goods 13334), on run2348 (East Indies, age 5). Items stay whole. Row 10 held
as pinned. Re-pinned with `repin_held.py --row 30 --write`.

**The value diff, 10203** (run2361, `print_ranges … item5145-row030-24000.rcx run2361/map-18 10200 10203 --all`):
10200 to 10202 agree on every line. On 10203 two ranges part, the units line's and the guys line's copy of one
figure. It is guy 2 of who 7's unit slot 4200 (record 200, TypeIndex 269, land, four figures), which is casting
(order 14, spell 651) over a move. Ours has `x`, `y`, `z` (38280, 25416, 57), and `des` and `last` there too. Theirs
has (38220, 25252, 66) for all of them. `track_dx`/`track_dy` are (0, 0) on both sides.

**What happened on 10203, on both sides.** Guys 1 to 3 change `gpiece` by −6336 (19227 → 12891, 31899 → 25563,
44571 → 38235). Guy 1's track goes (0, 0) → (72, 216). Guy 2's goes (−96, 144) → (0, 0). The unit's move is
re-aimed to (41112, 22152) (`order.flags` 5, `path.length` 13 → 1). Nothing re-seats the figures. Guy 1 stays on
guy 0's point on both sides. On 10232 the pieces swap back (`gpiece` 31899, track (−96, 144)), and guy 2 is on its
offset (38220, 25252) on both sides.

**Which side acted: ours.** Ours moved guy 2 onto its leader. Theirs left it where its tracked body stood.

**The listing.** `Guy::update_gpiece@005d8530` writes `gpiece` (`:47`) and, for a crew figure, `track_dx`/`track_dy`
and `+0xd0` (`:60`–`:68`). It writes nothing else: a piece with no track zeroes the track and leaves `x`/`y` and
`des`. Then, for a figure with no track, `Guy::move@005d9240` goes straight to `des` (`LAB_005d96cb`,
`set_new_location(des, 0)`). Only guy 0's crew loop writes that `des`, to guy 0's point: `Guy::set_new_location@005d86f0`
`:81`–`:82`, and `Guy::set_angle`'s twin. So the figure stands off its leader until guy 0 moves or turns. This crate
modelled a trackless crew figure as always standing on guy 0's body. That is true from a seating, and false after a
swap with no re-seat.

**Built.** [`Guy::parked`] (`crates/sim/src/units/anim.rs`) holds a trackless crew figure's own point and `des`
while they are not guy 0's. `Sim::update_gpiece`'s tracked → trackless arm sets it from the dropped body, and its
trackless → tracked arm starts the new body there. `Sim::crew_des` writes its `des` and clears it on a snap. The
movement step's figure heads take `last` from it and then make `Guy::move`'s trackless arm
([`Guy::parked_move`]): straight to `des`, and back on the leader there. The placements clear it: `seat_guys`,
`guys_last_on_point`, the age snap, the type change, the transport's unload and the lethal seat. The guys line,
`guy_points` and `coll_kill_guy` read it through [`Guy::point`].

**Test**: `a_crew_figure_whose_track_is_dropped_keeps_its_point` (sim, `units/anim/tests.rs`). **Mutation**:
`update_gpiece` parking nothing fails it on `parked`; `tools/mutate.py`, `mutation: held — zsh exited 101`.

**After.** `print_ranges … 10200 10295` reads 0 ranges. The score test reads units 11,790 → 11,819 states agreeing.

**Diff-backed**: guy 2's point from 10203 to 10231 and its re-track on 10232, on row 30. That `update_gpiece` writes
no point is read from the listing.

**Not established.**
- A parked figure prints the unit's `last_speed`/`avg_speed`. Theirs' figure has its own (`+0x80`/`+0x84`). The two
  were 0 on both sides here, with the unit standing.
- When the crew loop runs outside the movement step (an order's `set_angle(…, 0)`), ours snaps the parked figure at
  its next head, one frame later than the original would if its `Guy::move` came after. No row has reached it.
- What swapped the pieces on 10203 (the unit's `unit_masks & 0x80000` did not change) is not read. Both sides agree
  on the pieces.

~~**The next word, 11819** (units). run2361's ranges end at 10295, so the next word needs a ranges take.~~ Taken
(run2381) and built: §77, row 30 whole.

**The next word, 10203** (units, guys). run2361's ranges end at 10295, so the next word's widening is on disk.

## 77. Parity held out, twentieth: row 30 from 11819, a repair find on an ally's building is read as my own number (item 5199)

**Row 30 is whole: 13,715 of 13,715 states on all twelve lines**, on run2348 (East Indies, age 5). Before this it
parted on 11819 (units; guys and ammo 11820, world 11821, builds and groups 11825, leaders and cities 11826, deaths
11835, goods 13334). Row 10 held as pinned. Re-pinned with `repin_held.py --row 30 --write`.

**The value diff, 11819** (run2381, `print_ranges … item5145-row030-24000.rcx run2381/map-18 11815 11820 --all`):
11816 to 11818 agree on every line. On 11819 units record 161 parts. That is who 7's Citizen in slot 3648
(TypeIndex 50, land, uid 466), standing at (48408, 32184). It finished its walk on 11818 with `orders.count` 0 on
both sides. On 11819 ours has `orders.count` 2: a move to `orders_x`/`orders_y` (48072, 33960) and an order with a
target. Ours also has `unit_masks` 8651784 (theirs 8650760, `0x400` in ours alone) and a new `dest_angle`. Theirs has
0 orders and stays at (48408, 32184). It prints `idle` 4 and takes its first order on 11855.

**Which side acted: ours.** A probe behind `RON_PROBE_5199`, committed and reverted whole, caught the enqueue. On
the tick that makes state 11819, `work → do_idle → think_peasant → find_repair_spot → swarm_around_last` queues
`Repair` on who 5's `5/2100` (our slot 579, at (48000, 34368), `damage` 49). The same probe printed every one of who
7's repair finds in the game. The first 51 are all its own buildings, and this one on 11818 is the first that is
an ally's.

~~**The listing.** `ObjectsData::find_any_building@00659ca0` with `SEARCH_FRIENDLY` keeps an ally's building. It
returns the object number and leaves the owner in `this->find_who`. `Unit::find_repair_spot@00604320` never reads
`find_who`. The tile test reads `objects[this->who][o]` (`field_0x14 + who × 0x1c`, then `+0x10`/`+0x14`), and the
swarm is `action_swarm_around(o, this->who, QUEUE_LAST, REPAIR, 0)`. So an ally's find names my own object of that
number. `Group::action_swarm_around@0070fbe0` returns with no order when that object's `+8 & 1` is clear.
`find_repair_spot` still returns 1, so `think_peasant`'s AI arm stops there (§5.10 of `docs/ORDERS.md`: `find_build_spot
or find_repair_spot or find_gather_spot`), and the citizen stands idle. Who 7 has no building numbered 2100.~~

~~**Built.** `Sim::find_repair_spot` (`crates/sim/src/orders/jobs.rs`) keeps the search as it was. When the nearest find
is not mine, it takes my building of that number: the last occupant of my number's slot. The tile test reads that
building's position. A dead occupant answers `true` with no order. A number I never used answers `true` with no
order (a `SEAM`: the original reads a never-initialised slot's position).~~

~~**Test**: `an_ally_s_damaged_building_is_read_as_my_own_number` (sim, `orders/all_gathering_tests.rs`). **Mutation**:
repairing the find itself (`if true`) fails it on its no-order assert; `tools/mutate.py`, `mutation: held — zsh
exited 101`.~~

**Struck by item 5228** (§108): `SEARCH_FRIENDLY` keeps the searcher's own buildings alone.
`find_any_building` asks `Search::valid_search@0067daa0` with the candidate's owner as `this` (`659e44`), and the
first arm (`SEARCH_FRIENDLY = 1`, `67daca`) answers 0 unless that owner is the searcher. So who 7's search on 11818
found nothing of who 5's, `find_repair_spot` answered 0, and the citizen's idle there is the later arms' answer.
The row stays whole under the corrected rule (`the_twentieth_held_out_games_score_as_pinned_rows_10_and_30` green on
item 5228's tree), and the test is `an_ally_s_damaged_building_is_no_find`.

**After.** `print_ranges … 11816 13714` reads 0 ranges. The score test reads 13,715 of 13,715 on every line.

**Diff-backed**: the idle citizen on 11819 to 11854, on row 30, and the whole row to the original's close. ~~The
listing alone backs the swarm on my own live building of the same number, which no row has reached.~~ Row 133 of the
twenty-fourth reached it, and theirs did not swarm (§108).

**Not established.**
- ~~What a never-used number's slot holds. The original reads its position for the tile test without crashing, so
  the slot holds an object. If its tile failed the test, the answer would be 0 and `find_gather_spot` would run.
  Here theirs stayed idle, which fits 1.~~ No such read happens: the find is always mine (§108).
- What gave theirs' citizen its order on 11855 is not read. Both sides agree from there to the close.
- ~~Other callers of `find_any_building` that pass `SEARCH_FRIENDLY` and then read the number under their own `who`
  have not been listed.~~ Moot: a `SEARCH_FRIENDLY` find is the caller's own (§108; `crates/sim/src/air.rs` and
  `cities/rally.rs` already read case 1 so).

## 78. Parity held out, twenty-first: row 85 from 2560, a rival's wonder quarter is of its live clock (item 5195)

**Row 85's first parting moves 2560 → 9328** (units and guys; world 9446, cities 9455, ammo 9441, groups 9449,
builds and leaders 9451, deaths 9458, goods 9879), on run2370 (Great Lakes, Industrial start, the Huge map with
eight seats). Items become whole, 13,333 of 13,333, beside walls: 2 of 12 lines. Ours is no longer over on 9909:
it is over on 13333, the tick after the original's close on 13332, won by team 3 (`won` 0xa0, `defeated` 0x5f,
victory type 1, defeat type 5), so `GAME_END` (81, 84) → (82, 84). Re-pinned with `repin_held.py --row 85 --write`.

**The booking's mechanism was not the leaf.** The solve's two-byte fits all named leaders record 0's
`who..ally_mask` range, which is the whole `LeaderData` image from `who`, not its alliances. The ranges name record
2's `make_list`.

**The value diff, 2560** (run2379, `print_ranges … item5178-row085-24000.rcx run2379/map-14 2558 2560 --all`):
2558 and 2559 agree on every line. On 2560 three ranges part, all leaders record 2 (who 2, the American computer,
team 0), `make_list[k]` 307 to 309, as (`t`, `val`):

| k | ours | theirs |
|---|---|---|
| 307 | 536 Versailles, 228,571 | 535 Angkor Wat, 228,571 |
| 308 | 535 Angkor Wat, 228,571 | 533 Porcelain Tower, 152,380 |
| 309 | 533 Porcelain Tower, 152,380 | 530 Colosseum, 152,380 |

Every other field of the three entries agrees (`escrow` 1, `city` 2, `cat` 8). Theirs' list is ours' without
Versailles (TypeIndex 536, `BASE_BUILDTYPES` 414 + 122 in `buildingrules.xml`). The values agree wherever both hold
an entry, so the difference is a predicate, not a price.

**The sites.** `--rec builds:-1` on 2560 holds two Versailles sites, equal on both sides: who 1's `1/2034` (unstarted,
`job_counter` 0, `frame_started` −1) and who 5's `5/2028` (`job_counter` 156,328, `constr_time` 700,000, 22 %). Who
1 and who 5 are rivals of who 2 (teams 0, 1, 0, 1, 2, 3, 2, 3). Who 5 is French (tribe 10).

**The listing.** `Leader::create_buildings@006c1be0`'s wonder branch walks every seated leader. A rival with the
type queued drops it when a site's `job_counter (+0x48) / vslot +0x18c(0)` passes `0.25`. Build vslot `+0x18c` is
`BuildData::construct_time@0062d5c0` (`vtables.txt`): the live clock, the stored `+0x50` with the American first
wonder, the Hanging Gardens, the President near and the Iroquois senate applied. For a French wonder only the
President arm can apply: `700,000 · 100 / (THEPRESIDENT_BUILDING_SPEED 33 + 100)` = 526,315, and 4 · 156,328 =
625,312 is past it. Ours divided by the stored 700,000, under it, and kept the offer.

**Built.** `wonder_value`'s rival arm divides by [`Sim::construct_time_of`], the clock `rival_wonders` already reads
(item 5106), cross-multiplied in `i64` (`crates/sim/src/ai/ai_build.rs`). Test:
`a_rival_s_quarter_is_of_its_live_clock_with_its_president_near` (sim, `ai/ai_build/tests.rs`): a rival's site 22 %
through its stored clock keeps the offer, and its President beside it drops the offer. Mutation: the divisor back at
`constr_time` turns it red on the second assert; `tools/mutate.py`, `mutation: held — zsh exited 101`.

**After.** `print_ranges … 2558 13333` reads 0 ranges: the record holds sets to 8370, where the tracer's 20 GiB
cap ended it, so every line agrees on 2558 to 8370. ~~The next word, **9328** (units, guys), lies past the record.~~
Taken (run2383, the pass) and built: §81, row 85 to 9441.

**Diff-backed**: every line through 9327 on row 85, and the make-list on 2560. That the President arm is the one that
applied to `5/2028` is read from the listing (the only arm a French wonder reaches) and the closed print, not from a
probe of ours' clock on that site.

**Not established.**
- The original's compare is `float` (`__real_3e800000 < (float)job / (float)time`). Ours is the exact rational. The
  two part only where the quotient's rounding lands on the other side of 0.25 (the same `SEAM` as `rival_wonders`).
- The ally arm (`num_queued[t]` of an ally, the type dropped whatever the progress) is unchanged and was not read
  against the listing here.

## 79. Parity held out, twenty-first: row 105 from 6485, two pushes that cancel still take the body's turn (item 5196)

**Row 105's first parting moves 6485 → 7749** (deaths; units, builds, ammo and guys 7974, world 7978, leaders 7980,
groups 7983, cities 7986, goods 8138, items 10192), on run2371 (East Indies, Modern start, the Huge map with eight
seats). Ours' game no longer ends on 16015 before the original's close on 17337. Re-pinned with `repin_held.py --row
105 --write`. Row 85 holds as pinned on the same score. **Row 45 moves 5313 → 7967** on the tree with item 5193 merged
(units; items whole). Not read there.

**The value diff, 6485** (run2380, the ranges take from 6481; `print_ranges … item5178-row105-24000.rcx
run2380/map-18 6481 6486`). 6482 to 6484 agree on every line. On 6485 units, ammo and guys part, and nothing of it is
the solve's two fits:

| record | field | ours | theirs |
|---|---|---|---|
| `2/2167`, `2/1650` (TI 294, air) | `order.air.cruising_alt` | 1700, 1500 | 1600, 1700 |
| `4/0`, slot 1321 (TI 272, land) | guy `angle`, `cur_anim` | 123348992, 0 | 505123840, 8 |
| `7/849` (TI 245) | `order.move.pause` | 3 | 1 |
| ammo 3 to 27 | `land_x`, `land_y`, the spline | … | … |

**The direction: ours drew once more, early in the tick.** Theirs' draws on trace frame 6484 (`report.py … draws 6484`,
run2380) are 182 on the game's generator. Ours' are 185 (a probe on `Rng::get` behind `RON_PROBE_5196`, committed and
reverted whole). The seed entering the tick is `fb1f3487` on both sides. The sites line up one for one through
`GameDaemon::calc_market`'s three. Then ours spends one draw theirs does not:
`guy_set_anim < do_turn_anim < guys_follow_on < process_movement_on` for `4/0`. Every later draw is one value off.
The three aircraft's `cruising_alt` and the scatter's landings are those draws. Two gaia birds' walk coins (`9/16`,
`9/18`, TI 402) then roll the other way and spend two more `walk_variant` draws, which is the 185.

**Why ours turned.** On 6484 both dumps hold `4/0` idle on its point, no order, `collide_frame` 6483 with `4/93`, and
the guy's `angle` 505123840 against its `des_angle` −515964928. **Both print `guy_flags` 10, bit 2 set.**
`Guy::move@005d9240`'s at-des arm reaches `turn_towards` only behind `guy_flags & 2` clear (`LAB_005d9362`), so theirs'
body stands. Ours gated on the facing against `frame_facing`. A probe on `push_turn` named what set the bit on 6483,
after `4/0`'s own walk. Two boat-collision pushes (`detect_boat_collision → turn_idle`) turned the guy 505123840 →
696011264 on a bearing of 1618804736, then 696011264 → 505123840 on −515964928. Each `Guy::do_turn` moved the angle,
so each set the bit (`Movement::turned`). The pair left the facing back on `frame_facing`, so ours read no turn.

**Built.** `process_movement_on` reads `Movement::turned` before its head clears it. The gate is now the facing off
`frame_facing` **or** a push since the last clear (`crates/sim/src/movement/step.rs`). Test:
`two_pushes_that_cancel_still_take_the_body_s_turn` (sim, `movement/collide/tests.rs`). A standing unit pushed away
and back keeps its facing for one walk and turns on the next. Mutation: dropping the push half (`pushed && false`)
turns the body to 894784853 (`tools/mutate.py`, `mutation: held — zsh exited 101`).

**Diff-backed**: every line through 7748 on row 105; both dumps' `guy_flags` 10 on 6484; the 182 seeds against ours'
first 182. Read from ours' probe alone: the two pushes and their angles. Theirs' pushers are not named; the bit's
being set is the dump's.

**Not established.**
- Which units pushed `4/0` on 6483 in either walk. The probe named the arm (`turn_idle`), not the pusher.
- Whether any other reader of the facing against `frame_facing` stands for `guy_flags & 2`. `body_follow`'s
  `turned_this_frame` takes the new value. No other reader was found.

**The next word, 7749** (deaths). `print_ranges … run2380/map-18 7745 7750`: 7745 to 7748 agree. On 7749 two
records part, deaths 71 and 74, at bytes 8, 12 and 16 of `first_frame..unit_crew`: ours `0xb4`, `0x1e`, `0xa2`,
theirs `0x9d`, `0x16`, `0xa1`. The same on 7750. Units part on 7974. run2380's ranges cover both.


**Row 105 from 7749: a trackless crew figure's record lies on guy 0's body (item 5202).** The first parting moves
7749 → 7974 (units, builds, ammo and guys; deaths 7749 → 7991, 7,854 → 7,991 states agreeing; groups 7983, leaders
7980, world 7978, cities 7986, goods 8138, items 10192, as before). Re-pinned with `repin_held.py --row 105 --write`;
row 85 holds as pinned on the same score.

*The value diff, 7749* (`print_ranges … run2380/map-18 7747 7750 --rec deaths:-1`). Who 1's Supply Wagon `1/55` (TI
63, land, three figures, pieces 4237, 16909 and 29581, no track on any: `track_dx`/`track_dy` 0 on both dumps) dies
on sim frame 7748, `cur_anim` 19 (dtype 3, a direct blow; the type is neither foot nor mounted, so no lethal turn
re-lays the crew), ammo −1. Three records: 69 (guy 0) agrees on both sides at (60573, 46870, z 161). Records 71 and 74,
the two crew figures, part at bytes 8, 12 and 16 of `first_frame..unit_crew`, the record's `x`, `y` and `z`:

| record | figure | ours `x`, `y`, `z` | theirs `x`, `y`, `z` |
|---|---|---|---|
| 71 | 1 (16909) | 60596, 46878, 162 | 60573, 46870, 161 |
| 74 | 2 (29581) | 60596, 46878, 162 | 60573, 46870, 161 |

*The direction: ours laid the crew on the unit's `pos`.* On 7748's dump the unit's `x`/`y` is (60573, 46870) and every
figure's body (60536, 46864): the unit's point runs a step ahead of the guys'. `Sim::figure_point`, which
`death_lie` reads, took guy 0's own body for figure 0 and the unit's `pos` for a crew figure with no `Follow`. The guys
line has printed a trackless crew figure on guy 0's body since item 4460 (CHECKSUM §23.12), and theirs' records lie
there. A probe on `relay_crew_on_turn` (committed and reverted whole) printed no line for `1/55`: the lethal turn is
not the path.

**Built.** `figure_point` lays a trackless crew figure on guy 0's body, or on its own parked point
(`Guy::parked`, item 5193), as the guys line does (`crates/sim/src/observe.rs`). Test:
`a_trackless_crew_figure_s_record_lies_on_guy_zero_s_body` (sim, `combat/fight/tests.rs`). Mutation: the crew back on
the unit's `pos` (`tools/mutate.py`) turns it red, figure 1 at (60596, 46878): `mutation: held — zsh exited 101`.
After: `print_ranges … 7745 7980` reads no deaths range; units, builds, ammo and guys part first on 7974.

**Diff-backed**: every line through 7973 on row 105, records 69, 71 and 74 on 7749 and 7750. Read from ours' code
alone: that the unit's `pos` was (60596, 46878) on 7748's tick; the dumps print only the state after it.

**Not established.**
- The `figure_point` change moves where the door draws a trackless crew figure too (`observe.rs`, the door's
  figures). No renderer pin was run in the lane.

**The next word, 7974** (units, builds, ammo, guys). `print_ranges … 7745 7980`: who 1's `1/34` (slot 2367, TI 329)
targets `ox` 2006 in ours and 2037 in theirs (`order.target` `uid` 261 against 231; `order.attack` `in_range` 0 against
1, `new_ord` 1 against 0), and builds 2006 and 2037 swap `targeted`. Also on 7974: `2/115`'s (TI 294) `cruising_alt`
1600 against 1800, `3/28`'s (TI 131) guy `end_time` and `cur_anim`, `7/22`'s (TI 245) `cur_anim`. run2380's ranges
cover it.

**Row 105 from 7974: `check_target`'s range test reads the slot, never the health (item 5205).** Row 105 is
**whole**: every line agrees on all 17,338 states, to the original's close on 17337. The first parting moves 7974 →
none. Re-pinned with `repin_held.py --row 105 --write`. Row 85 holds as pinned on the same score. The twenty-first
reads 5 of 8 (`TWENTY_FIRST_LINE` (4, 8) → (5, 8)).

*The draws on 7973.* Both sides enter 7973 at seed `95c9ebed`. Theirs (`report.py … draws 7973`, run2380) spends 274
draws on the game's generator, and ours 272. Ours' count comes from 5196's `Rng::get` probe with its raw-caller print,
committed and reverted whole. **The seeds cannot align two lists from one seed in**: one generator from one seed
gives one sequence, so the alignment is by site. Through index 18 the sites match. At 19 theirs' `Unit::fight+0x9b0`
(the one-in-five re-search, who 1's `1/18`, TI 349) is ours' `do_attack_fight` roll. At 20 theirs spends
`GameAccess::rnd` inside `fight`. That is the radar-jam roll at `5fee5a`, an `ANTI_AIR` type's, for who 1's Cruiser
`1/34` (slot 2367, TI 329, sea, `recharging` 0) swinging at who 7's `7/2037`. Ours' `1/34` never reaches `fight_as`,
and every draw after it is one off. That is 2/115's `cruising_alt` and the ammo's landings on 7974.

*The direction: ours dropped 2037 at the re-search.* The target is a building, so `fight`'s re-search runs with no
roll: the target's vslot `+0x18` answers 0 and `find_new_target` is called, as ours does. `find_new_target` kills the order and searches. Probed on 7973, the ring
walk holds two candidates. `7/2037` (building 370, an unfinished site: active 0, damage 30, no health) is at
`attack_dist` 1044, valid and in range by the slot. `7/2006` (building 402) is at 1660. Ours' `check_target_reaches`
refused 2037: the Cruiser floats in another `tregion`, and `is_in_range` answered false on the site's health. The
search handed 2006 (score 2). `unit_masks2` took `NOT_FIRING`: 20 ours against 4 theirs on 7974. Theirs re-took 2037
and swung.

*The rule.* `Object::check_target@00649e00` asks the eight-argument `ObjectData::is_in_range@006486b0` with its sixth
argument 0. That function's head reads the target slot's `flags & 1` and, for a unit, `is_on_map`, and nothing else.
That is ours' `is_in_range_struck`. **Built**: `check_target_reaches` asks it
(`crates/sim/src/combat/fight/target_valid.rs`). Its other caller, `guard_check_target`, is the same `check_target`
call. Test: `a_site_with_no_health_in_another_region_is_taken_in_range` (sim, `combat/fight/tests.rs`). Mutation:
`is_in_range` back in the test (`tools/mutate.py`) turns it red, `left: None`: `mutation: held — zsh exited 101`.
After: `print_ranges … 7970 8200` reads 0 ranges.

**Diff-backed**: every line on all 17,338 states of row 105. Read from the listing alone: `006486b0`'s head has no
health term. The score is what backs it for this caller.

**Not established.**
- `is_in_range_at_margin`'s other callers still ask the health term (the SEAM on `is_in_range_struck`, parked
  2051). This item moved only `check_target`'s.

## 80. Parity held out, twenty-first: row 65 from 6583, a group attack on a dead unit's slot is issued (item 5200)

**Row 65's first parting moves 6583 → 11124** (units; ammo, deaths and guys 11125, leaders and world 11126, builds and
cities 11134, groups 11148, goods 11423, items 12798), on run2369 (Great Sahara, age 4, the Huge map with eight
seats). Row 45 held as pinned. Re-pinned with `repin_held.py --row 65 --write`.

**The value diff, 6583** (run2378, `print_ranges … item5178-row065-24000.rcx run2378/map-7 6580 6583`; item 5194):
6580 to 6582 agree. On 6583, group 387 (who 6, army 4) has `order_num` 51 ours and 52 theirs. Its 83 live members
hold four orders ours and five theirs. Theirs' head is an `ATTACK` (10) on each, ours' an `ATTACK_TO` (2) or a
`GROUP_ATTACK_TO` (21). who 1's `targeted` rises in theirs (record 44, uid 384: 6 → 22).

**Which side acted: theirs.** run2382's packet at logger frame 6582, with `step4.py` running `Objects::process_all`
and then `Objects::inc_time`, makes one `Group::action_attack@00712490` on group 387 in tick 6582. It is
`Group::finish_insert@0070e620`'s (`+0x21f`), with `(0x2e, 1, 0, QUEUE_LAST, 0)`, inside army 4's charge
(`Army::charge@006f9a90`, from `Object::do_damage+0x21d7` under `inc_time`). The charge's `action_move_to` sets the
leader's action orders aside (`Group::set_up_insert@0070e520`) and re-issues them. Theirs' leader is `6/14` (TI 190,
`GroupData::find_leader` on the packet). It holds `[ATTACK 1/44 (flags 0x10), ATTACK_TO, ATTACK_TO, ATTACK 1/46
(flags 4), ATTACK_TO]`, so four copies carry the action bit. The re-issues are `action_move_near` twice, the attack,
and `action_move_near`: four bumps on top of the charge's one, 47 → 52.

**Ours** (a probe on `group_finish_insert`, reverted whole) saves the same four copies `[(2, 5), (2, 5), (10, 4),
(2, 5)]` under its leader. Case 10 resolves `(46, 1, uid 323)` to its slot's unit, and `group_action_attack` refused
it: `live false`. who 1's record 46 is absent from both sides' ranges from 6582. Uid 323 is dead, and the copy in the
leader's queue still names it.

**The listing.** `Group::action_attack@00712490` asks `GroupData::is_on_map` and `-1 < param_1` (`whom`), and nothing
of the target's life. It then reads `objects[whom][o]` through its vtable (`+0x18`, `+0x20`, `is_active_build`).
With `mandatory` 0, the members' retarget gives each one `find_melee_target`'s nearest (§10 of `docs/GROUPS.md`). The
eight targets theirs' members hold on 6583 are that retarget's. This crate refused a dead unit as its own line, on the
reading that the original's callers never hand one. `finish_insert`'s case 10 hands one whenever the leader's queued
attack has died.

**Built.** `Sim::group_action_attack_slot` (`crates/sim/src/groups/group/actions.rs`) is case 10's entry. It takes a
unit target whose slot is held, alive or not. A building target keeps `struck` (a city at zero health is still on
the map). `Sim::group_action_attack`, every other caller's entry, keeps the liveness test. Lifted for every caller,
the twentieth's row 90 (whole on 24,001 states) parted on 13203 (groups, guys, units, world), and `GAME_END` fell 81 →
80 of 84. So some caller of ours hands a dead unit where the original's does not. That is A18's standing `Differs`
row in `crates/sim/src/core/sibling_reads.rs` (item 5087's same lift parted run1994 and run1954 at 13203); which
caller is not read (parked 5200b). Case 10's entry is a `Built` row of its own.

**Test**: `a_copied_attack_on_a_dead_unit_s_slot_is_issued` (sim, `groups/group/tests.rs`): `group_action_attack`
refuses the dead unit, `group_action_attack_slot` issues it. **Mutation**: case 10 sent through
`group_action_attack` makes 5,748 ranges differ on 6580..6590; `tools/mutate.py`, `mutation: held — zsh exited 1`.

**After.** `print_ranges … run2378/map-7 6580 6833` reads 0 ranges differ. The score test reads units 6,583 →
11,124 states agreeing, of 14,511.

**What is not established.**
- Which of ours' other callers of `group_action_attack` hands a dead unit that the original's never does. Row 90 of
  the twentieth parts on 13203 when the test is lifted for all (parked 5200b).
- A unit's slot recycled to a new object before the copy is re-issued: ours' `object_holding` answers the slot's
  current unit and the original reads the slot's object, so they should agree, but no capture reaches it.
- A dead building target still takes `struck`'s test. No capture hands `finish_insert` a copied attack on a gone
  building.

**The next word, 11124** (units). run2378's ranges end at 6833, so the next word needs a ranges take.

## 81. Parity held out, twenty-first: row 85 from 9328, a bribed unit's trackless crew face the unit's angle (item 5201)

**Row 85's first parting moves 9328 → 9441** (units, guys and ammo; world 9446, groups 9449, builds and leaders 9451,
cities 9455, deaths 9458, goods 9879, items and walls whole), on run2370 (Great Lakes, Industrial start, the Huge map
with eight seats). Row 105 held as pinned. Re-pinned with `repin_held.py --row 85 --write`.

**The value diff, 9328** (run2383, `print_ranges … item5178-row085-24000.rcx run2383/map-14 9326 9328 --all`): 9326
and 9327 agree on every line. On 9328 four ranges part, the units line's and the guys line's copies of two figures of
who 1's unit record 88 (TypeIndex 269, land, four figures, at (641, 38567)), which neither side prints on 9327. Guys 1
and 3 have no track (`gpiece` 19227 and 44571). Ours has their `angle` and `des_angle` −2029096344; theirs has
1927872512 for both, with `last_angle` 1927872512 on both sides. Guy 0 reads `angle` −2029096344, `last_angle` and
`des_angle` 1927872512 on both sides; guy 2 (track (−96, 144)) reads 1927872512 on both. The unit's `angle` (`+0x50`)
is 1927872512 and `dest_angle` 1431655765 on both.

`--rec units:88` over 9324 to 9340: from 9329 guy 0 turns (2146566760, then 2027262568) and the trackless crew turn
with it on both sides. Every field of the unit agrees from 9329.

**Which side acted: ours.** A probe behind `RON_PROBE_5201`, committed and reverted whole, put a backtrace in
`guy_set_angle` and `do_turn_anim` for who 1's 88. It fired once, on the tick from 9327: `work → do_cast →
do_cast_targeted → cast_bribe_unit → unit_swap_team → copy_figure → set_new_location_turning → guy_set_angle`, the
angle 1927872512 with the snap. Unit 88 is the copy who 1's Bribe made, and its birth is why 9327 prints no record 88
of who 1.

**The listing.** `Unit::swap_team@006118d0` sets the copy down with `set_new_location(…, 1, 1)`. Its `param_4` arm
calls `Guy::set_angle(guy 0, angle, 1)`, and `Guy::set_angle@005d9010:64` snaps every crew figure from the type's
`+0x304` up to the same angle, `angle` and `last_angle` both (`set_angle(crew, des_angle, 1)`), with `des_angle`
written at `:28`. The per-guy loop that follows (`006118d0:81`–`105`) copies the old figure's `angle` (`+0x18`) back
onto the squad alone, `0 .. guy_mark`, which is guy 0. Nothing turns the crew to it. `Guy::do_turn@005d97a0:37`
turns a trackless crew figure with guy 0 on guy 0's next turn, which `Guy::move`'s standing arm makes on the next
frame because guy 0's `des_angle` is not its `angle`. This crate printed a trackless crew figure with guy 0's
facing always (`guy_record_bytes`), which is true from any turn or snap of guy 0 and false between the copy and the
next turn.

**Built.** [`Guy::own_angle`] (`crates/sim/src/units/anim.rs`) holds a trackless crew figure's own `angle` while it is
not guy 0's. `copy_figure` (`crates/sim/src/spells/bribe.rs`) sets it to the unit's `angle` on the live arm when that
differs from the copied facing. The guys line prints it as `angle` and `des_angle`. It is cleared by guy 0's
`do_turn` (`Sim::do_turn_anim`), by the movement step when guy 0's facing moved (the trackless crew's late heads),
by a snapping crew loop (`Sim::crew_des`) and by `seat_guys`. The heads take `last_angle` from it while it stands,
and `update_gpiece`'s trackless → tracked arm starts the new body facing it.

**Test**: `a_bribed_unit_s_trackless_crew_face_the_unit_s_angle` (sim, `spells/cast/tests.rs`). **Mutation**: the
copy's crew left with no own angle fails it on guy 1's `angle`; `tools/mutate.py`, `mutation: held — zsh exited 101`.

**After.** `print_ranges … run2383/map-14 9326 9445` reads nothing on 9328 to 9440. The score test reads units and
guys 9,440 → 9,441 states agreeing, of 13,333.

**Diff-backed**: guys 1 and 3's `angle` and `des_angle` on 9328, and the turn with guy 0 from 9329, on row 85. That
the crew loop snaps before the squad's copy is read from the listing.

**Not established.**
- A copy whose guy 0 does not turn on its next frame (its `guy_flags & 2` set by a push, say): the crew would keep
  their own angle into a second frame, and ours clears it only on guy 0's turn or a snap. No row has reached it.
- A tracked crew figure that loses its track keeps its own `angle` in the original (`Guy::update_gpiece@005d8530`
  writes none). Ours' `update_gpiece` tracked → trackless arm does not carry it (§76 carries only the point).
- The bribe's target's owner, and why who 1's caster cast on 9327, are not read. Both sides agree on the cast.

**The next word, 9441** (units, guys, ammo). On 9441 `print_ranges … 9326 9445` parts who 1's record 24 (slot 447,
TypeIndex 100, at (1128, 35832)) on guy 0's `cur_anim` (ours 12, theirs 13), who 5's record 164 (slot 1817,
TypeIndex 137, at (62664, 32952)) on `end_time` (ours 44, theirs 34) and `cur_anim` (1, 0), who 5's record 181 (slot
2137, TypeIndex 100) on `cur_anim` (11, 13), and ammo record 4's landing (`land_x`/`land_y` (63933, 29950) ours,
(63925, 29956) theirs). run2383's ranges cover it. **Answered by item 5206** (§85): one idle roll ours took for
another unit's trackless crew figure earlier on the tick; row 85 is whole.

## 82. Parity held out, twenty-first: row 65 from 11124, a captain's `near` is read by its number (item 5203)

**The value diff, 11124** (run2385, `print_ranges … item5178-row065-24000.rcx run2385/map-7 11120 11124 --rec
units:284`): 11120 to 11123 agree. On 11124 fourteen ranges part, all in who 4's unit record 284 (TI 136, at
(33720, 66552)). Ours: `collide_frame` 11123, `collide` 24, four orders `[MOVE, ATTACK 7/38 uid 615, ATTACK_TO,
GUARD]`, `orders_x`/`orders_y` (34872, 64248), path 18. Theirs: `collide_frame` 11122, `collide` 23, orders
`[ATTACK 7/116 uid 647, ATTACK_TO, GUARD]` (the print shifts where the kinds differ), `orders_x`/`orders_y` the
unit's own cell, `dest_angle` none, path 16. `7/38` and the collider `4/261` agree on both sides on every state of
the window. The unit's `near_o`/`near_who` read `116`/`7` on both sides from 11121.

**Which side acted: theirs.** run2386's packet at logger frame 11123, with `step4.py` running the tick's two
halves and a hook on `Unit::kill_current_order@005e2cb0`, makes one kill on the unit. It comes from
`Unit::change_target@005e36c0`, called from `Unit::do_move@005f7b30` at `005f8216` with `(38, 7, 116, 7)`. This is
the captain retarget (`docs/COMBAT.md` §37.2): the unit is a captain from 11123 on both sides, and `near` is in
reach. `change_target` rewrites the action's target to `7/116` and pops the chase above it.

**Why ours did not.** A probe on ours' arm (reverted whole) printed `captain` true on 11123 and
`active(near)` false. Ours keeps `near` as the slot its search found, `Unit(3939)`, which holds `7/116`'s uid 595,
now dead. The original keeps the **number** (`UnitData +0x34`/`+0x36`) and reads `objects[near_who][near_o]`
(`do_move@005f7b30:252`–`:283`). After the death the number was handed on to uid 647, which is alive, in reach, not
a poor target and admitted. That is the holder theirs' `change_target` writes (the order's uid `0x287`).

**Built.** `Sim::near_holding` (`units/store.rs`) answers `object_holding(near_who, near_o)`, and `do_move`'s
captain retarget reads `near` through it. A `Built` row in `core/sibling_reads.rs` (4.28; read 129 → 130 of 134 →
135, agreeing 114 → 115). Test `a_captain_s_near_is_the_holder_of_its_number_not_the_dead_slot`. The mutation
restoring the slot read is held (`mutate.py`, `print_ranges … run2385/map-7 11122 11126` exits 1, 298 ranges).

**After.** `print_ranges … run2385/map-7 11120 11400` reads 0 ranges differ. The score test re-pinned row 65 with
`repin_held.py --row 65 --write`: units 11124 → 13677, guys 11125 → 13677, world 11126 → 13679, ammo 11125 →
13681; items and goods whole to 14,511. Row 45 holds as pinned.

**What is not established.**
- `near`'s other readers keep the slot: `Unit::work`'s arm in `orders/think.rs` (`unit.near`) and a building's
  `near` (`combat/fight/projectiles.rs`, `air.rs`). None is read at its address here (5203a).
- ~~The re-pinned score's `over` is 14236: our walk holds `Sim::game_over` from 14236, where the original closes on
  14510. That is past the parting on 13677 and not read here.~~ Gone with the row whole: §86 (item 5207).

**The next word, 13677** (units and guys). run2385's ranges run to 14509.

## 84. Parity held out, twenty-first: row 45 from 7967, a captured city's old centre leaves its city before it closes (item 5197)

**Row 45's first parting moves 7967 → 9707** (units; guys already 9707, world 9708), on run2368 (Great Sahara, age 1,
the Huge map with eight seats). Read on run2384's ranges (7963 to 13283); no take.

**The value diff, 7967** (`print_ranges … item5178-row045-24000.rcx run2384/map-7 7963 7967 --all`): 7964 to 7966
agree. On 7967 units record 128, who 5's Light Horse `5/128` (TI 209, land, uid 174), reads `damage` 15 → 21 ours and
15 → 20 theirs, `damage_frac` 0 on both. Both write `damage_frame` 7966, `damage_who` 6 and `damage_o` 2062.

**What struck it.** Ammo record 20 (`owner` 6, `o` 2062, aimed at `whom` 5 `ox` 78, launched at (30663, 38694),
`total_time` 24) lands on 7966 and strikes `5/128` instead. who 6 holds no object 2062 on 7964 to 7967. The building
at the launch point is `5/2075`, type 415 (`TOWN`, 0x19f), `founder` 6, `damage` 2740 of 2750: who 6's Town, captured
and handed over with ten hit points while its arrow was in flight. Both sides price the blow on the closed slot
(`docs/COMBAT.md` §7.1).

**The sum.** A probe on `do_damage_round` (`RON_PROBE_5197`, reverted whole) printed ours' inputs: `attack_of` 100,
the type's 90 and `build_attack_terms` 10 (who 6 holds Obsidian, `OBSIDIAN_ARCHERS_ATTACK × 10`), the target's
armour 4, net 6. `BuildData::attack@0062e610` adds its garrison terms only past `flags & 0x20 && city >= 0`.
`Cities::capture_city@00733380:1157` reads the old record's building, and `:1170` writes its `+0x72` to `0xffff`
before `:1171`'s `close(5)`. So theirs' closed slot has no city and prices the arrow at 90, net 5. Ours kept the
city (`close_city` clears its members, and the centre is not one of them).

**Built.** `Sim::capture_city` (`crates/sim/src/cities/city.rs`) reads the old centre off the record at entry and sets
its `city` to `None` before its close. `close_building_for`'s city arm already took its border-fix branch for the
closed record, so the close is unchanged. The probe, re-run, printed attack 90 and dmg 5, and 7966..7967 read 0
ranges differ.

**Test**: `a_captured_city_s_old_centre_takes_no_garrison_term` (sim, `cities_tests.rs`): an Obsidian holder's city
centre reads 10 live and 0 once captured and closed. **Mutation**: the `city = None` write removed;
`tools/mutate.py`, `mutation: held — zsh exited 101` (`+0x72 is −1`, left `Some(0)`).

**After.** `print_ranges … run2384/map-7 7966 9800` reads units and guys first parting on 9707.

`docs/CITIES.md` §7.3 step 8 is not amended: `## 7. Capture` stands at its size ceiling. This paragraph is that
step's `:1170`.

**What is not established.**
- Whether a captured fort or Tower (`swap_team` with no city) leaves anything on its closed slot that a later round
  reads. No row reaches one.

**The next word, 9707** (units, guys). who 5's `5/235` and `5/236` (TI 133) each take an `ATTACK` (10) on who 2's
`2/82` (uid 114) in ours and `2/40` (uid 67) in theirs; `5/236`'s path and `order.move` follow. run2384's ranges cover
it.

## 85. Parity held out, twenty-first: row 85 from 9441, a trackless crew figure an order has just turned is not idled (item 5206)

**Row 85 is whole: 13,333 of 13,333 states on all twelve lines** (units, guys and ammo 9441 → whole; world 9446,
groups 9449, builds and leaders 9451, cities 9455, deaths 9458 and goods 9879 → whole), on run2370 (Great Lakes,
Industrial start, the Huge map with eight seats). The twenty-first reads 5 of 8 (`TWENTY_FIRST_LINE` (4, 8) →
(5, 8)). Row 105 held as pinned (7974). Re-pinned with `repin_held.py --row 85 --write`.

**The value diff, 9441** (run2383, `print_ranges … item5178-row085-24000.rcx run2383/map-14 9439 9442 --all`): 9439
and 9440 agree. On 9441 the figures §81 names part on `cur_anim` and `end_time`, and ammo record 4 on its landing;
on 9442 twenty-nine ranges part on eleven units' animations, three more landings, a move's `retry` and a gather's
`wait`. Many random values parting on one state is a draw offset.

**The draws, tick 9440.** Theirs takes 512 game draws (`report.py run2383/map-14/rontrace.log draws 9440`), ours 464
(a probe on `Rng::get` with backtraces, `RON_PROBE_5206=9440`). Both enter at seed `9632fb6e`. By site, the two lists
agree for 166 draws (the armies' `find_target`, the fights' figures, `find_attack_pos`). From index 166 theirs takes
five `Guy::set_anim` draws before the farm animal's two, ours six. Every later block is the one-draw shift: the
birds' coins (90 theirs, 30 ours) and the road costs (155, 166).

**Which side acted: ours.** A second probe named ours' sixth draw: `guy_set_anim < set_anim < do_guard`, the stand's
`set_anim(CHAR_DEFAULT, 0, 1)` for who 7's `o 315` (TypeIndex 123, two figures, the second trackless), on its first
idle frame (`idle` 1). Its order before the guard (type 10) left both figures on the turn slot 22 (`cur_time` 2 of
31). The guard's `unit_set_angle` turned the unit back to its post, from facing −882874880 to heading −1527119872.
Ours spared guy 0, whose pair reads apart, and rolled figure 1's idle (`crew_des` this frame). Both dumps print the
same record for `7/315` on 9441 (`cur_anim` 21, `cur_time` 1, `end_time` 31 for both figures, and `idle` 1): guy 0's
turn later in the frame sets the crew on the new turn, so the roll changed only the stream.

**The listing.** `Guy::set_anim@005da300:184`, the turn arm of the idle request's early returns, reads the figure's
own `des_angle` (`+0x64`) against its `angle` (`+0x18`). A non-snap `Unit::set_angle` writes the trackless crew's
`des_angle` and leaves its `angle` (item 3762, [`Sim::crew_unturned`]), so between the guard's turn and guy 0's next
`Guy::do_turn` the crew figure's own pair reads apart and the turn arm returns. Ours' `guy_settled` answered true for
every trackless crew figure. Item 1338's "the trackless crew is not spared" holds once `Guy::do_turn` has written the
pair equal.

**Built.** `Sim::guy_settled` (`crates/sim/src/units/anim.rs`) answers a trackless crew figure `!crew_unturned`. The
attack deferral, which asked `crew_unturned` beside it, now reads the one test.

**Test**: `a_trackless_crew_figure_an_order_has_just_turned_is_not_idled` (sim, `units/anim/tests.rs`). It covers
both sides: no draw on the turning frame, and one roll for the crew a frame on. **Mutation**: the crew arm answering
`true` again fails it.

**After.** `print_ranges … run2383/map-14 9436 9700` reads 0 ranges. The score test reads all twelve lines 13,333
of 13,333.

**Diff-backed**: ours' one extra draw on tick 9440 and the game whole after it, on row 85. That the original's
early return reads the crew figure's own pair is from the listing; that a non-snap `set_angle` writes the crew's
`des_angle` is item 3762's reading.

**Not established.**
- A crew figure on a turn whose `cur_time` has run past its end on the guard's frame takes the arm's rewind (`cur_time`
  0) in the original. Ours takes the same rewind through the same branch, but no row has printed it.
- What order type 10 was for `7/315`, and why it ended on 9440, is not read. Both sides agree on it.

**The next word.** None on row 85: the game is whole to the original's close on 13332.

## 86. Parity held out, twenty-first: row 65 from 13677, a trackless crew figure an order has just turned plays its turn out (item 5207)

**The value diff, 13677** (run2385, `print_ranges … item5178-row065-24000.rcx run2385/map-7 13676 13678`): 13676
agrees. On 13677 units and guys part on eleven records of six players at once: guy `end_time` and `cur_anim` (who 2's
`2/46` 75 ours, 60 theirs; `2/52` 33 and 123, `cur_anim` 0 and 3; who 8's `8/1` 30 and 99), who 2's `2/205` guard
`retry` 6 and 8, `5/141` `targeted` 2 and 1, and two move offsets that trade values: `3/180`'s `order.move` `off_x`,
`off_y` (120, 696) ours and (504, 312) theirs, `4/85`'s (504, 312) ours and (120, 696) theirs. Many random-looking
values on one state is a draw offset.

**The draws.** Both sides enter the tick at seed `814f6e01`. Theirs' trace frame 13676 holds 104 game draws
(`report.py … draws 13676`); ours' (an `Rng::get` probe with the units' marks, reverted whole) holds 106, and its
first 104 seeds are theirs' in order, its last two theirs' first two on 13677. Counted by site, ours has two more
`Guy::set_anim+0x97a < Unit::do_guard+0x7f4` (the guard's idle stand on the post, `SITE_GUARD_IDLE`): 20 to 18.
Aligned by site, theirs' draw 14 is one stand and draw 15 `2/46`'s `Unit::fight+0x9b0`; ours spends 14 and 15 on
who 2's `2/34` and 16 on `2/45`, and `fight` at 17. Every consumer after it took the seed two later, which is the
row of partings above.

**Which side acted: ours, two draws it does not owe.** `2/34` is a Supply Wagon (TI 64, land), three figures (guy 0
and two trackless crew), guarding, all three on `cur_anim` 22 (`CHAR_TURN_RIGHT`) with `cur_time` 10 and `end_time`
30, and agreeing on both sides on 13676 and 13677. Its unit `angle` moves 2027683840 → 2040594432 on the tick: the
guard's facing moved, so `do_guard` calls `Unit::set_angle` (snap clear) and then the stand's `set_anim(CHAR_DEFAULT,
0, 1)`. `Guy::set_anim@005da300`'s slot `0x15`/`0x16` early return asks the **figure's own** `des_angle` (`+0x64`)
against its `angle` (`+0x18`). `Unit::set_angle`'s crew loop has just written each crew figure's `des_angle` and left
its `angle`, so the pair reads apart and theirs returns without a draw. Ours asked `guy_settled`, which answers yes for
every trackless crew figure, and rolled each crew figure's idle. `2/45` (TI 136, one figure) resets its animation on
both sides (`cur_time` 5 → 1), which is theirs' one stand.

**Built, and found built.** This lane built the turn early return in `Sim::guy_set_anim` as `!guy_settled ||
crew_unturned`, the attack deferral's pair (item 3762). Item 5206 landed the same rule first, on row 85's tick 9440
(§85), inside `guy_settled` itself: a trackless crew figure is settled unless `crew_unturned`. The merge keeps 5206's
code and drops this lane's edit to the return, so row 65 whole is §85's rule reaching a second row. This lane's test
`a_trackless_crew_figure_an_order_has_just_turned_rolls_no_idle` stays as row 65's holder (three figures, turned
through `unit_set_angle`; unturned, the crew still rolls, item 1338). The mutation (the return back to the pre-rule
test), through `tools/mutate.py` on this lane's tree before the merge and scored by `print_ranges … 13674 13680`'s own
exit, is held: exit 1, 281 units ranges from 13677.

**After.** `print_ranges … run2385/map-7 13674 14000` reads 0 ranges differ. The score test prints row 65 whole:
14,511 of 14,511 states on all twelve lines, `first` empty, and **ours' end 14236 → none**. Our walk no longer holds
`Sim::game_over` before the original's close on 14510. Re-pinned with `repin_held.py --row 65 --write`. Row 45 holds
as pinned (9707).

**What is not established.**
- The other `guy_settled` reader past the attack deferral and this return: `guy_follow_anim`'s `settled`
  (`anim.rs`, `Guy::move:55`) already folds `crew_unturned` in. No other is read here.
- The game's end itself: ours no longer ends early, and the original closes on 14510. `game_end::`'s `ENDS` pin for
  run2369 is re-pinned to what our walk now prints (see the journal); the close's own frame is not diffed here.

## 87. Parity held out, twenty-first: row 45 from 9707, the captain re-search's find is written over the head attack (item 5208)

**Row 45's first parting moves 9707 → 22114** (groups alone; the other eleven lines whole, 24,001 of 24,001), on
run2368 (Great Sahara, age 1, the Huge map with eight seats). Read on run2384's ranges and run2393's packet.

**The value diff, 9707** (`print_ranges … item5178-row045-24000.rcx run2384/map-7 9703 9707`): 9703 to 9706 agree.
On 9707 ten ranges part, all on who 5's `5/235` and `5/236` (TI 133): `order.target` `ox` 82 ours and 40 theirs, `uid`
114 ours and 67 theirs, and `5/236`'s path, `orders_x/y`, `dest_angle`, `order.move` and guy `des_angle` after it. Both
candidates are who 2's Light Horse (TI 209) and agree in every field on 9706.

**Which side acted.** On 9706 `5/235` holds `[ATTACK 2/2021, GROUP_ATTACK_TO]` in group 327. Its `fight`'s captain
arm re-searches (`find_new_target(this, &who, 0)`, `005fdee2`). The attack-move look wins `2/40`.
`attack_move_add` hands it to the group (`group_action_attack`, `QUEUE_FIRST`), and the member loop's own search for
`5/235` wins `2/82` and adds it to `5/235` and `5/236`. Up to here both sides match: ours' probe (`RON_PROBE_5208`,
reverted whole) and theirs' `step4.py` run on run2393's packet (`docs/RUNS.md`) read the same calls. Theirs then
writes again. `--watch` on the head `AttackOrder`'s `whom`/`uid` (`TargetOrder +0xc`/`+0x10`) names
`add_attack_order+0x4d`/`+0x78` writing `2/82`, and then **`Unit::fight@005fd4d0+0xaea` and `+0xb17`** writing `2/40`.

**The listing** (`005fdf68`–`005fdfea`, `fight:430`–`:451`). When the find `(o, who)` differs from the order's target:
if `order_type()` is `ATTACK`, `recharging` (`UnitData +0xae`, `types.txt`) is 0, and the find is not `fight`'s entry
pair (`local_20`/`local_24`), then `update_order()`'s vslot `+0x3c` view takes `+8 = o`, `+0xc = who` and
`+0x10 = objects[who][o] +0x30` (the uid). After that comes `unit_masks2 |= 0x10`. Ours set the mark and left the
head's target as the add wrote it.

**Built.** `Sim::research_retarget` (`crates/sim/src/orders/attack.rs`) writes the find's `(ox, whom, uid)` into the
head `ATTACK` under those three conditions, then sets the mark. It replaces the SEAM on the entry-pair return.
`5/236` copies its captain's order as before. `print_ranges … run2384/map-7 9706 13283` reads 0 ranges differ.

**Test**: `the_re_search_s_find_is_written_over_the_head_attack` (sim, `combat/fight/tests.rs`) covers four cases: the
write, and none under `recharging`, a find that is the entry pair, or a head that is not an `ATTACK`. **Mutation**:
the write removed; `tools/mutate.py`, `mutation: held — zsh exited 101`.

**What is not established.**
- The cavalry archer's arm (`iVar13 != 0`, `find_melee_target` writing `cavarch_o`/`cavarch_who`/`cavarch_uid`) is
  still a SEAM. No row reaches it.

**The next word, 22114** (groups alone). The checksum's first parting is groups on 22114 (the score's pair
1770014439, 267273916). ~~run2384's ranges end at 13283, so no range on disk covers it. A ranges take from about 22110 is the next
row's first act.~~ Taken as run2402 and built by item 5209, §88: the row is whole.

## 88. Parity held out, twenty-first: row 45 from 22114, a find normalizes its slot's record when every member is dead (item 5209)

**Row 45's first parting moves 22114 → whole** (groups, the twelfth line; the other eleven were whole to 24,001), on
run2368 (Great Sahara, the Huge map with eight seats). Read on run2402's groups ranges from 22106 to the end.

**The value diff, 22114** (`print_ranges … item5178-row045-24000.rcx run2402/map-7 22108 22115 --all`): 22108 to
22113 agree. On 22114 one record parts, groups record 130 (who 2, pool slot 2, `army` −1, `stamp` 22006): `num` 1
ours and 0 theirs, `role` 329731 (`0x50803`) ours and 0 theirs, and its member arrays (`list[0]` = 26) in ours alone.
The member is `2/26` (TI 133), which died on the tick that makes 22105; both sides kept it listed from 22105 to 22113.

**Which side acted.** Theirs: something normalized record 130 on the tick that makes 22114. `Group::normalize@00711540`
prunes a dead member and then calls `find_role`, which writes 0 on an empty record; `Group::get_num@00714700` on a
record with `army` −1 prunes the dead without `find_role` and would leave `role` standing. So the writer is
`normalize` or `Groups::process@006fa210`, and slot 2's turn under `Groups::process`'s cursor is 22082 and 22146, not
22113. Ours (probe `RON_PROBE_5209`, reverted whole): two live who-2 units, `2/22` and `2/25` (TI 133), still name
slot 2 in `group_ptr` and are not in its list. On the tick that makes 22114 `2/22` reaches `nearby_normalize`, the
port of `Object::find_nearby_target@00648da0`'s normalize at `649978` (decompile `:495`–`:499`). `seat_of` answers
`None`, because no seat lists `2/22` and the one seat on slot 2 has no live member, so ours normalized nothing.
Theirs normalizes `groups[objects[who][o] +0x80]` with no test on the record.

**Built.** `Sim::nearby_normalize` (`crates/sim/src/orders/attack.rs`): when `seat_of` answers `None` and the unit's
`group_ptr` names a slot, the slot's own record (`Sim::pool_seat`) is normalized. `print_ranges … run2402/map-7 22106
24000` reads 0 ranges differ.

**Test**: `a_find_normalizes_its_slot_s_record_when_every_member_is_dead` (sim, `groups/group/tests.rs`).
**Mutation**: the fallback answering `None` (`.filter(|_| false)`); `tools/mutate.py`, `mutation: held — zsh exited
101`.

**What is not established.**
- `seat_of`'s other readers. The fallback is built in `nearby_normalize` alone; every other `normalize` caller
  (twenty-one in the executable: `Group::is_attacking_to`, `kill_group_move`, `distribute_attack`, …) that this crate
  reaches through `seat_of` still answers nothing for a unit whose slot's members are all dead. No row reaches one.

## 89. Parity held out, twenty-second: residue 15 on the Huge map with eight seats, declared, taken and pinned as found (item 5198)

**The rule** (DECISIONS 179 §4, 182 §3): the row rule's next at the Huge size, residue 15's eight rows, the fourth
battery's (rows 15, 35, …, 155: three Great Sahara, two East Indies, two Southwest Mesa, one Great Lakes by
`MAP_STYLE`), again on `MAP_SIZE` 5 with §73's recipe: eight seats, the lobby's own two and the six nations of item
5100's Huge lobbies, four teams of two by place (0, 1, 0, 1, 2, 3, 2, 3), to 24,000 with the fifteenth's human. The
fourth battery played these lobbies on the small map with two seats; the original had not played any of them at
the Huge size with eight. Residue 15 has no ninth row while `Start:` counts 163.

**The declaration is item 5198's first commit** (`9e1f1b86f`, pushed and named to the driver before any file; no
word changed the booked shape): `held_twenty_second.rs`, `TWENTY_SECOND_EIGHTS` (the eighteenth's),
`HELD_OUT_TWENTY_SECOND` and `TWENTY_SECOND_HUMANS`, printed by `RON_HELD_OUT_PRINT=22` and held by
`the_twenty_second_rows_are_the_rule_s_on_the_huge_map_with_eight_seats` (seen red under `tools/mutate.py` with the
teams `0, 1, 0, 1, 2, 2, 3, 3`: `mutation: held — zsh exited 101`, `row 15: the lobby the rule named, seated`).
Every row's lobby holds two seats of its own and takes all six additions; every row builds at 90 by 90 (no New
World) and gives the rule a human; none refuses. No row seats a tribe twice: the lobbies' own computers (tribes 11,
6, 22, 13, 13, 19, 0, 19) are none of the additions' (20, 21, 12, 10, 14, 7). The battery `TWENTY_SECOND` is
`run2394 + k`, on `BATTERIES`, off `SPENT`, with its seam walk and an empty `FALLBACK` row;
`a_battery_s_rows_are_the_row_rule_s` holds it to residue 15 at the Huge size, and the Huge map's next is residue 3.
`repin_held.py` finds its rows by run (`REPLAYED`, 2394 to 2401), and `NEWEST` is the twenty-second's table.
`ORDINALS` names the twenty-third.

**As found, 6 of 8 whole** (`TWENTY_SECOND_LINE` (0, 0) → (6, 8); runs 2394 to 2401, `docs/RUNS.md`; scored on the
trunk of the hour, `64606cbb3`). Each row's first parting, ours then theirs:

| row | map, start age | run | states | whole | first parting |
|---|---|---|---|---|---|
| 15 | Southwest Mesa, 0 | 2394 | 24,001 | 12 | none |
| 35 | Great Sahara, 1 | 2395 | 24,001 | 12 | none |
| 55 | East Indies, 2 | 2396 | 5,189 (closed on 5188) | 12 | none |
| 75 | Great Lakes, 3 | 2397 | 4,220 (closed on 4219) | 12 | none |
| 95 | East Indies, 7 | 2398 | 4,337 (closed on 4336) | 7 | leaders 3421 (2268440802, 2570823651); units 4171 |
| 115 | Southwest Mesa, 0 | 2399 | 24,001 | 1 (walls) | units, guys 3988 (units 397424978, 1453668675) |
| 135 | Great Sahara, 0 | 2400 | 24,001 | 12 | none |
| 155 | Great Sahara, 0 | 2401 | 24,001 | 12 | none |

- **Six rows whole as found**: four to 24,000 (rows 15, 35, 135, 155) and two to the original's close (55, 75).
  Lines 80 of 96; reach 84 % of states, 93 % of the first 6,001.
- **Row 95 parts earliest**, the leaders line on 3421 and units on 4171, an East Indies game from the eighth age
  (`STARTING_TECHNOLOGY` 7); its other seven lines agree to the close on 4336. Row 115, a Southwest Mesa game from
  the first age, parts on units and guys together on 3988; walls alone agree to 24,000.
- **Rows 15 and 115 are one map**: both Southwest Mesa on seed 12345, the human's start and orders the same
  (`TWENTY_SECOND_HUMANS` rows 0 and 5), the lobbies differing in their computer (tribe 11 against 19) and
  `DIFFICULTY`. One is whole to 24,000 and the other parts on 3988.
- **The game's end** (`GAME_END` (84, 84) → (87, 87); `ENDS` with run2396 to run2398): all three closed rows end on
  the original's tick, the human defeated (`defeated` 0x01, defeat type 0), row 95 though it parted on 3421.
- **The strata** (`AS_FOUND_BY_START_AGE`): first-age (32, 53) → (35, 57), rows 15, 135 and 155 whole and 115
  parted; later-age (17, 59) → (20, 63), rows 35, 55 and 75 whole and 95 parted.
- **The takes' length and size.** Run2394 to run2401 ran 08:37 to 11:22 −05:00 on 2026-12-12, one at a time on lane
  1 with a 600 s stall limit, every one `success` at its first launch, no page fault. The five that ran to 24,000
  took 1,680 to 1,795 s; the three that closed early, 333 to 389 s. The take directories hold 8.3 GiB together by
  `du`, 382 MiB (run2394) to 4.2 GiB (run2395); the disk read 144 GB free at the first launch, 166 GB at the last
  (other trees' reaps between).

**What is not established.** Whether the two parted rows part on one rule or two: no leaf is read before the last
pin (DECISIONS 170 §4). The solves are in item 5198's journal. The seam walk (`held_seams`) was not run, on 5126a's
ground.

## 90. Parity held out, twenty-second, row 95 from 3421: a Russian capital's plunder is the captor's (item 5210)

**The word**: row 95 (East Indies from the eighth age, run2398, closed by the original on 4336) parted on leaders
alone on 3421, and the take held sums only (§89). **The take**: run2403, every line's ranges from 3417 to 4336
(`RUNS.md`), agreeing with run2398 on every frame.

**The value diff on 3421** (`print_ranges … item5198-row095-24000.rcx run2403/map-18 3417 3421 --all`): 3418 to
3420 agree. On 3421 ten ranges part, all `LeaderDataEncrypt` `bucket` words:

| leader | Food | Timber | Wealth | Knowledge | Metal | Oil |
|---|---|---|---|---|---|---|
| who 1 (Russians), 3420, both | 13857 | 13572 | 18050 | 7618 | 12908 | 15376 |
| who 1, 3421, ours | 14357 | 14072 | 18550 | 7618 | 13408 | 15877 |
| who 1, 3421, theirs | 13857 | 13572 | 18050 | 7618 | 12908 | 15377 |
| who 5 (French), 3420, both | 12572 | 14863 | 14736 | 3923 | 15144 | 15652 |
| who 5, 3421, ours | 12572 | 14863 | 14736 | 3923 | 15144 | 15652 |
| who 5, 3421, theirs | 13072 | 15363 | 15236 | 3923 | 15644 | 16152 |

(Oil's extra 1 is the tick's income, on both sides.) **Both sides pay 500 of every good but Knowledge on 3421, to
different leaders**: ours to the Russians, theirs to the French. That is the first-capital arm of the capture's
plunder (§8.3 of `docs/CITIES.md`, `CAPITAL_PLUNDER` 500): the French took the Russian capital on both sides, the
cities line agreeing throughout, and ours took the Russian-steal arm.

**Which side acted, read**: `Cities::capture_city@00733380:471`–`:495` sets the steal flag (`uVar26`, `local_2c`)
from `has_tribe_bonus(O, 0xd)` and `RUSSIAN_PLUNDER_STEAL`, and then, on a game whose version is newer than
`xpack_rtm_version`, to `local_30 == 0`, where `local_30` is the captured city's `flags & 0x10` (the capital) read
at `:151`; an older game steals every city. Both arms (`:656`, the city; `:882`, the first capital) read that flag.
The crate tested the tribe and the constant alone.

**The build**: `Sim::plunder_on_capture` (`crates/sim/src/cities/capture.rs`) asks `!was_capital` beside the two.
Every game the crate plays is the Extended Edition's, as `version_newer` answers elsewhere (item 4818).

- `print_ranges … run2403/map-18 3417 4336`: leaders agree to the close; the first parting is units on 4171 (who 7's
  record 7: `orders.count` 3 ours, 2 theirs, head `order.type` 26 against 3), then guys and world 4172, deaths
  4173.
- **Test** `a_russian_victim_steals_a_city_s_plunder_and_not_its_capital_s` (sim, `cities_tests.rs`).
- **Score**: row 95's leaders 3,421 → 4,337 agreeing; whole lines 7 → 8; first parting 3421 → 4171 (units).
  Re-pinned with `repin_held.py --row 95 --write`.

**What is not established.** That the capture on 3421 is who 5's of who 1's capital is read from the payment, not
from a printed capture (the cities line is in no ranges take). `Build::plunder@00623660`'s Russian arm has no
version test, and is left as it stands. ~~**The next word is units on 4171**, who 7's record 7, on run2403's ranges.~~
Answered by item 5213 (§93): the dying Citizen holds its place in the bell's ten, and row 95 is whole.

## 91. Parity held out, twenty-second: row 115 from 3988, an age's snap is not a turn (item 5211)

**Row 115's first parting moves 3988 → whole** (units and guys, then builds 6353 and the rest; walls alone were whole):
all twelve lines agree on all 24,001 states of run2399 (Southwest Mesa, the first age, the Huge map with eight
seats). Read on run2404's ranges from 3984 to 4238.

**The value diff, 3988** (`print_ranges … item5198-row115-24000.rcx run2404/map-10 3984 3989`): 3985 to 3987 agree.
On 3988 one record parts, who 7's Citizen `7/7` (TI 50, land, order `GATHER` on `7/2001`): guy 0's `angle`,
−659292160 ours and −727121920 theirs. Both sides hold the unit's `angle` (`+0x50`) −727121920, `dest_angle`
−659292160, guy 0's `des_angle` −727121920, `last_angle` −659292160, and the walk restarted (`cur_anim` 26, `1/15`).
On 3989 theirs plays the gather's `27 1/32`, `stopped` 1; ours turns then, a frame late. The solve's one-byte fit
(record 13's `myhits..launch_frames`) is not the parting.

**Which side acted: ours skipped the standing turn.** On the tick that makes 3987 the unit arrives from a move, and
who 7 enters an age after the units; `Sim::age_snap_units` snaps the figure to its heading, the move's angle
−659292160. On the tick that makes 3988 the gather turns the unit to −727121920 with `Unit::set_angle(a, a, 0)`, and
the figure, on its point, is owed the turn. `Guy::move@005d9240:108` takes it when `guy_flags & 2` is clear, at once
for a standing foot figure (`turn_speed` instant on `last_speed` 0). Ours (probe `RON_PROBE_5211`, reverted whole)
read the bit as `facing != frame_facing`, −659292160 against −834011136, the facing its own step left before the
age: the snap had moved `facing` and not `frame_facing`. In the original only `Guy::do_turn@005d97a0:15` sets the
bit, `Guy::process@005e0230:28` clears it after each `Guy::move`, and `Guy::set_angle@005d9010` (the age's snap,
`set_angle(guy, +0x50, 1)`) writes `+0x64`, `+0x18` and `+0x1c` and no `guy_flags`. So theirs' bit was clear.

**Built.** `Sim::age_snap_units` (`crates/sim/src/tech/gain.rs`) writes `frame_facing` with the facing, as
`Sim::guy_set_angle`'s snap arm does. `print_ranges … run2404/map-10 3984 4238` reads 0 ranges differ, and the score
test reads row 115 whole to 24,001; row 95 is unmoved.

**Test**: `an_age_s_snap_leaves_the_next_standing_turn_to_the_figure` (sim, `harness_tests.rs`). **Mutation**: the
`frame_facing` write dropped; `tools/mutate.py`, `mutation: held — zsh exited 101`.

**What is not established.**
- Rows 15 and 115 are one map, seed and human order stream, and row 15 is whole. Whether who 7 meets the same
  arrival, age and gather in row 15 was not read.
- The other writes of `facing` outside a turn (`Sim::plane_snap_angle`, `ai::transport`'s unload, `gaia::flock`)
  were not checked against this bit; no row reaches one at a parting (5211a).

## 92. Parity held out, twenty-third: residue 3 on the Huge map with eight seats, declared, taken and pinned as found (item 5212)

**The rule** (DECISIONS 179 §4, 182 §3): the row rule's next at the Huge size, residue 3's eight rows, the fifth
battery's (rows 3, 23, …, 143: three Great Sahara, two East Indies, two Great Lakes, one Sea Power by `MAP_STYLE`),
again on `MAP_SIZE` 5 with §73's recipe: eight seats, the lobby's own two and the six nations of item 5100's Huge
lobbies, four teams of two by place (0, 1, 0, 1, 2, 3, 2, 3), to 24,000 with the fifteenth's human. The fifth
battery played these lobbies on the small map with three seats; the original had not played any of them at the
Huge size with eight. Row 163, the ninth of residue 3 now that `Start:` counts 164, is past the rule's eight, as
the nineteenth's row 160.

**The declaration is item 5212's first commit** (`6587784da`, pushed and named to the driver before any file; no
word changed the booked shape): `held_twenty_third.rs`, `TWENTY_THIRD_EIGHTS` (the eighteenth's),
`HELD_OUT_TWENTY_THIRD` and `TWENTY_THIRD_HUMANS`, printed by `RON_HELD_OUT_PRINT=23` and held by
`the_twenty_third_rows_are_the_rule_s_on_the_huge_map_with_eight_seats` (seen red under `tools/mutate.py` with the
teams `0, 1, 0, 1, 2, 2, 3, 3`: `mutation: held — zsh exited 101`, `row 3: the lobby the rule named, seated`).
Every row's lobby holds two seats of its own and takes all six additions; every row builds at 90 by 90 (no New
World) and gives the rule a human; none refuses. The lobbies' own computers are tribes 12, 11, 18, 18, 9, 14, 11
and 15; two rows seat a tribe twice, as the twenty-first's rows 5 and 125 did: row 3 two Goths (Alaric, the
lobby's, and the third addition) and row 103 two Chinese (Wu Di, the lobby's, and Shi Huangdi, the fifth). The
battery `TWENTY_THIRD` is `run2405 + k`, on `BATTERIES`, off `SPENT`, with its seam walk and an empty `FALLBACK`
row; `a_battery_s_rows_are_the_row_rule_s` holds it to residue 3 at the Huge size, and the Huge map's next is
residue 13. `repin_held.py` finds its rows by run (`REPLAYED`, 2405 to 2412), and `NEWEST` is the twenty-third's
table; its `ENTRY` now takes the `None, // runNNNN: row R` line `cargo fmt` makes of a declared table (before,
the first row spanned the table and `test_the_real_table_parses` errored; seen red on the old pattern).
`ORDINALS` names the twenty-fourth.

**As found, 4 of 8 whole** (`TWENTY_THIRD_LINE` (0, 0) → (4, 8); runs 2405 to 2412, `docs/RUNS.md`; scored on the
trunk of the hour, `2bc9216c4`). Each row's first parting, ours then theirs:

| row | map, start age | run | states | whole | first parting |
|---|---|---|---|---|---|
| 3 | Great Sahara, 0 | 2405 | 24,001 | 12 | none |
| 23 | Sea Power, 0 | 2406 | 24,001 | 12 | none |
| 43 | Great Sahara, 0 | 2407 | 5,105 (closed on 5104) | 1 (walls) | units, groups 3393 (units 4085759424, 3735796188) |
| 63 | East Indies, 4 | 2408 | 9,830 (closed on 9829) | 1 (walls) | units, ammo, groups, guys, world 7275 (units 3616678158, 582803251) |
| 83 | Great Lakes, 5 | 2409 | 4,536 (closed on 4535) | 12 | none |
| 103 | East Indies, 6 | 2410 | 21,684 (closed on 21683) | 1 (walls) | world 4415 (1687307923, 653149942); units, guys 6584 |
| 123 | Great Lakes, 3 | 2411 | 24,001 | 1 (walls) | groups 2502 (4055046456, 4056095033); units 2778 |
| 143 | Great Sahara, 0 | 2412 | 13,509 (closed on 13508) | 12 | none |

- **Four rows whole as found**: two to 24,000 (rows 3, 23) and two to the original's close (83, 143). Lines 52 of
  96; reach 66 % of states, 85 % of the first 6,001.
- **Row 123 parts earliest**, the groups line on 2502 and units on 2778, a Great Lakes game from the fourth age
  (`STARTING_TECHNOLOGY` 3); the rest of its lines agree past 21,000. Row 43, a Great Sahara game from the first
  age, parts on units and groups together on 3393; row 103 on the world line alone on 4415, units following on
  6584; row 63 on five lines at once on 7275.
- **The game's end** (`GAME_END` (87, 87) → (89, 92); `ENDS` with run2407 to run2410 and run2412): rows 83 and 143
  end on the original's tick, the human defeated (`defeated` 0x01, defeat type 0). Rows 43 and 63 are not over in
  ours by the original's close. Row 103 is over in ours on 16367 against the original's 21684, won by team 3
  (`won` 0xa0, victory type 1, defeat type 5).
- **The strata** (`AS_FOUND_BY_START_AGE`): first-age (35, 57) → (38, 61), rows 3, 23 and 143 whole and 43 parted;
  later-age (20, 63) → (21, 67), row 83 whole and 63, 103 and 123 parted.
- **The takes' length and size.** Run2405 to run2412 ran 13:06 to 15:47 −05:00 on 2026-12-12, one at a time on lane
  1 with a 600 s stall limit, every one `success` at its first launch, no page fault. The three that ran to 24,000
  took 1,729 to 1,791 s; the five that closed early, 343 to 1,669 s. The take directories hold 9.5 GiB together by
  `du`, 247 MiB (run2412) to 3.7 GiB (run2410); the disk read 161 GB free at the first launch, 146 GB at the last.

**What is not established.** Whether the four parted rows part on one rule or several: no leaf is read before the
last pin (DECISIONS 170 §4). The solves are in item 5212's journal. The seam walk (`held_seams`) was not run, on
5126a's ground.

## 93. Parity held out, twenty-second, row 95 from 4171: the dying Citizen holds its place in the bell's ten (item 5213)

**The word**: row 95 (East Indies from the eighth age, run2398, closed by the original on 4336) parted on units
on 4171 after §90's build. **The take**: run2403 (`RUNS.md`), every line's ranges from 3417; no take was owed.

**The value diff on 4171** (`print_ranges … item5198-row095-24000.rcx run2403/map-18 4165 4172 --all`): 4165 to
4170 agree. On 4171 one unit parts: who 7's Citizen `7/7` (slot 45, `TypeIndex` 50, land) at (49368, 9880).

| field | ours | theirs |
|---|---|---|
| `orders.count` | 3 | 2 |
| head `order.type` | 26 (`GARRISON`, flags 4, `search` 1, into city 16's `7/2023`) | 3 (`EXPLORE_TO`) |
| `dest_angle` | 1102184448 | 1879703552 |
| `orders_x`, `orders_y` | 49368, 9880 | 50856, 11448 |

Guys and world part on 4172 and deaths on 4173, all from `7/7`'s walk.

**Which side acted.** Ours: a backtrace on the push names `Nuke::do_damage` → `take_damage_typed` →
`peasant_alarm` → `action_alarm` (the bell) → `action_garrison`. On 4170 the nuke at (46944, 7776) kills who 7's
Citizen `7/36` inside city 16, whose bell is clear, and the bell rings. Theirs rang it too: city 16's
`city_flags` read 1 on 4170 and 79 on 4171 on both sides. The eight other Citizens the bell sends agree
(`7/11`, `7/34`, `7/54`, `7/64`, `7/72`, `7/81`, `7/84`, `7/97`), so the two sides differ only in which
Citizens the bell takes.

**The rule, read.** The bell's walk (`Group::action_alarm@0070ec30`'s `0x40`-clear arm, `bell` in
`crates/sim/src/groups/alarm_view.rs`) takes Citizens cell by cell until `room` reaches the city's garrison
`limit`, 10 here. For each object on a cell it asks vslot `+0x8`, which on `Unit::vftable@00b417d0` is
`SubObjectData::is_active@0046cda0`, `flags & 1`. `Object::take_damage@00652020` calls the bell (`:176`–`:214`)
after the accumulate and before the kill arm, whose `close` clears that bit. So the Citizen being killed is
still active when the bell walks. This crate reads the bit as `health > 0` (`SimAlarm::obj_alive`,
`Sim::group_add`), and the dying Citizen read closed.

Ours took slots 679, 49, 1075, 1331, 904, 1274, 1461, 603, 846 and 45 (`7/7`, the tenth). Theirs counts
`7/36` (slot 1215, on the cell the walk reaches fifth). Its ten then fill on `7/64` (slot 846), and `7/7` is
never reached.

**The build**: `take_damage_typed` (`crates/sim/src/combat/fight/delivery.rs`) and `SimSuffer::hurt`
(`crates/sim/src/territory/suffer_view.rs`) write a killing blow's health after `peasant_alarm`, so the
victim is open through the bell. A blow that does not kill writes it first, as before.

- `print_ranges … run2403/map-18 4165 4336`: **0 ranges differ**. The row is whole to the original's close.
- **Test** `a_killing_blow_s_citizen_takes_its_own_place_in_the_bell_s_ten` (sim, `cities_tests.rs`), on the
  blow and on the attrition tick. **Mutations** (`tools/mutate.py`): either caller's health written before the
  bell, `mutation: held — zsh exited 101`.
- **Score**: row 95 units 4,334, guys 4,335, world 4,335 and deaths 4,173 → 4,337 of 4,337; every line whole.
  Re-pinned with `repin_held.py --row 95 --write`.

**What is not established.** The attrition caller is built by the same rule from the same reading. No capture
holds a Citizen killed by attrition inside its city with a bell to ring. Other readers of the bit inside the
bell's call (`garrison_view`'s `obj_alive`) see the victim open only because its health is unwritten; nothing
else in that call is known to read its hit points.

## 94. Parity held out, twenty-third: row 43 from 3393, a target on a forest tile is no melee asker's (item 5214)

**The word**: row 43 (Great Sahara from the first age, the Huge map with eight seats, run2407, closed by the
original on 5104) parted on units and groups on 3393 (§92), on sums alone. **The take**: run2414 (`RUNS.md`),
every line's ranges from 3389 to the close; `takes_agree.py` puts it frame for frame on run2407.

**The value diff on 3393** (`print_ranges … item5212-row043-24000.rcx run2414/map-7 3389 3393 --all`): 3390 to
3392 agree. On 3393 four ranges part, all from one look:

| record | field | ours | theirs |
|---|---|---|---|
| who 4's Solduri `4/73` (slot 686, TI 153, land) | `order.target` `(ox, whom, uid)` | (16, 1, 30) | (18, 1, 32) |
| `4/73` | `near_o`, `near_who` | −1, −1 | 18, 1 |
| who 1's Scout `1/18` (slot 204, TI 79, land) | `targeted` | 0 | 1 |
| group 258 (army 2, who 4) | `speed` | 28 | 25 |

On 3394 `4/72` follows the same way (`ATTACK` `1/16` ours, `1/18` theirs) and `4/73`'s chase path parts.

**Which side acted.** Both. `4/73` is a follower of the squad `4/71` (captain, `o_up` −1) → `4/72` → `4/73`,
walking group 258's `GROUP_ATTACK_TO`, and `(73 + 3392) % 15 == 0` puts its look on the tick that makes 3393
(`Unit::do_group_attack_to@005e74e0` → `find_melee_target(−1, NULL, 0, 1, 0)`). The captain's action is
`ATTACK` `1/16` on both sides (its ranges agree through 3393). Ours (`RON_PROBE_5214`, reverted whole): the squad
head (`melee_squad_head`, `find_melee_target@005ff9c0:32`–`:91`) found the captain's target valid and added it,
`attack_move_look` → `add_attack_order(4/73, 1/16, QUEUE_FIRST)`, with no `find_nearby_target`. Theirs wrote
`near_o` and bumped `1/18`'s `targeted`, and `Object::find_nearby_target@00648da0` is the only writer of
either (§33 of `COMBAT.md`). So theirs' head refused `1/16` and searched.

**The rule, read.** The head adds the captain's target only if `Object::valid_target(this, 16, 1)` answers.
`ObjectData::valid_target_const@006472c0` holds one test this crate's `Sim::valid_target_const` did not carry.
At `6473f0` it asks the asker's vslot `+0x130` (`UnitData::max_range@0060fe90`, 0 exactly when the type's range
`+0x1fc` is 0). Unless that answers, `6473fe`–`647441` read the TData byte (`world +0x138`) under the
target's point, tile `(x / 192, y / 192)`, and refuse when `& 0x30 == 0x30`, a forest. The Solduri is melee,
and `1/16` stands in a forest (its Iroquois forest cloak, `unit_masks & 0x800`, comes up on 3393 on both sides,
but `0x1000` is set, so `UnitData::is_seen` skips the stealth arm and that is not the gate). `COMBAT.md`
§12.1 states this arm, and parked 4810a recorded it unbuilt.

**The build**: `Sim::valid_target_const` (`crates/sim/src/combat/fight/target_valid.rs`) refuses a target whose
tile is forest (`tile_mask & SURFACE == SURFACE_FOREST`, the test `step_cloak` makes) to an asker whose
profile's `max_range` is 0.

- With the build the probe reads `valid false` for `1/16`. `4/73`'s `find_nearby_target` wins `1/18` (score
  1, `near` `1/18`) on the tick that makes 3393, and `4/72`'s on the next tick.
- `print_ranges … run2414/map-7 3389 5104`: **0 ranges differ on states 3389..=5104**. The row is whole to the
  original's close.
- **Test** `a_target_on_a_forest_tile_is_no_melee_asker_s` (sim, `combat/fight/tests.rs`): a melee asker is
  refused a forest tile's target and takes one on open ground; a ranged asker takes both. **Mutations**
  (`tools/mutate.py`): the arm off, and the arm on every asker, both `mutation: held — zsh exited 101`.
- **Score**: row 43, every line 5,105 of 5,105 (units and groups from 3,393, guys and world from 3,395, the
  rest from 3,447 to 3,869). Re-pinned with `repin_held.py --row 43 --write`; row 63 is unmoved.
  `TWENTY_THIRD_LINE` (4, 8) → (5, 8), and the twenty-third joins `SPENT` at this first leaf.
- **The game's end** (`GAME_END` (89, 92) → (90, 92)): row 43 is now over in ours on the original's tick, 5105,
  the human defeated (`defeated` 0x01, defeat type 0; `ENDS` run2407 (0, 0, −1, −1) → (0, 1, −1, 0)).

**What is not established.** A building asker takes the same test by `BuildData::max_range`, which this build
reads as the profile's `max_range` without reading that function. The target's point for a building is
`pos_of`, the building's own point, which no capture has put on a forest tile. The domain-0/1 closing test
(`0064748e`) is still not in the live port (COMBAT §12.1).

## 95. Parity held out, twenty-third: row 63 from 7275, a Culverin Mahout's first idle search takes a Man o' War (item 5215)

**The word**: row 63 (East Indies from the fifth age, run2408, closed by the original on 9829) parts on units,
ammo, groups, guys and world on 7275, and run2408 holds sums only. **The take**: run2415 (`RUNS.md`), every line's
ranges from 7271 to the original's close.

**The value diff on 7275** (`print_ranges … item5212-row063-24000.rcx run2415/map-18 7271 7275 --all`): 7272 to
7274 agree. On 7275, 77 ranges part:

| record | field | ours | theirs |
|---|---|---|---|
| groups 194 (who 3, 26 members, AI army 0) | `think_frame` | 7274 | 6978 |
| units `3/109` (Culverin Mahout, `TypeIndex` 264, land; group 194) | `orders.count`, head | 1, `ATTACK` (10) | 0 |
| units `3/109` | `near_o`, `near_who` | 77, 2 | −1, −1 |
| units `3/29`, `3/43`, `3/45` (`TypeIndex` 268), `3/47` (230), `3/82`, `3/91` (264), `3/100` (212) | `orders.count` | one more, an `ATTACK` at the head | — |
| units `2/57` (Man o' War, `TypeIndex` 344, water) | `targeted` | 1 | 0 |

The other partings on 7275 are `3/127` to `3/129` (`TypeIndex` 99; `unit_masks` bit `0x4`, and `3/127`'s step),
`4/263`'s figure animation, ammo record 0's flight (`land_x` 21622 against 21719, `total_time` 6 against 5) and
one world block body. None of them is walked back here.

**Which side acted: ours.** A probe on the walk (reverted whole) printed `Group::target_opportunity`'s entry on
7274 for group 194 (`Seat::Army(3, 0)`, last 6978): asker `3/109`, attacker `2/57` at (20856, 46680), `from_think`.
That is `Unit::think_attack@005f5a80`'s tail (`:175`–`:186`, this crate's `think.rs`), which hands a unit find to
the group. `3/109`'s `GUARD` (12) ended on the tick to 7274 on both sides, and `idle` reads 0 → 1 on 7275 on both,
so both sides ran its first idle `think` on 7274. Ours' search found; theirs added no order and left `near_o` at −1.

**What the search had in ours** (the same probe in `find_melee_target_as`): `range` −1, `r` 10 (the Culverin's
second range under the `+0x2b4 & 0x400` bracket), `radius` 4608 (the AI's `unit_respond_range × 0x180`), flags
`0`, stance aggressive, and the find `2/57` at distance 2282. The radius and the word are the listing's own
(`find_melee_target@005ff9c0:157`–`:197`; unit vslot `+0x130` is `UnitData::max_range`). The search is then
`Object::find_nearby_target@00648da0`, and **theirs refuses or never reaches the Man o' War inside it**.
`3/109`'s elephant figure held `2/57` (`ox` 57, `whom` 2, `cavarch_uid` 353) on both sides through its
attack-move, which fought it on the move (`cavarch_fight`).

**The build (item 5220): a melee-and-ranged searcher takes nothing of the sea.** `find_nearby_target@00648da0:65`–`71`
sets `local_50` for a unit searcher whose type carries `unit_flags & 0x400` (`MELEE_AND_RANGED`, the three
Mahouts), and `:328`–`:331` skips a candidate whose type's `+0x218` (the domain) is 1. The skip comes after the
`flags` filter and before `check_target`, so neither the find nor `near_o` is written. The cavalry archer's own
call (`param_4`) is exempt, which is why `3/109`'s elephant figure held `2/57` on both sides. Ours had no such arm
(`combat/fight/acquire.rs`, `find_nearby_target_as`). A sea building's type carries the domain too
(`BUILD_FLAGS b`), and ours reads it off the building's profile. Diff-backed: `print_ranges … run2415/map-18 7271
7276` prints 0 ranges differ, against 5215's 77 on 7275. Row 63's units, groups and guys move 7275 → 9455, 8691 and
9485, and nine lines are whole to the original's close (9829).

**The next word: 8691, groups.** `print_ranges … run2415/map-18 8686 8691 --all` prints one range: groups record
196 (who 3, `num` 0, `stamp` and `think_frame` 8588, `order_num` 1), `form` −1 ours, 0 theirs. Not walked back.

## 96. Parity held out, twenty-third: row 103 from 4415, an unmask unblocks the template's blocking tiles alone (item 5216)

East Indies, the seventh age's start, run2410 (21,684 states, the original's close on 21683),
`item5212-row103-24000.rcx`. World parted alone on 4415 (ours 1687307923, theirs 653149942); units and guys on
6584. The take held sums only, and the solve's first one-byte fit (range 2643 record 2619 `cell[7]`) was not the
parting. **The take**: run2416, `pass_takes.sh` from 4411 to 4665 (`--allow-early-end`, `cover=1`,
`RNG_MASK=0xfff`), pool lane 2, `success`, `takes_agree.py` against run2410 on all 4,666 frames.

**The value diff.** `print_ranges … run2416/map-18 4411 4416`: 4411 to 4414 agree. On 4415 two world ranges
part. Range 4898, record 4874 (cell (14, 54)), `cell` byte 18, `bad`: **ours 12, theirs 15**. Range 8124,
`mask` bytes 157793, 157795 and 157797, the high bytes of tiles (56, 219), (57, 219) and (58, 219): **ours
0x05, theirs 0x25**, the tile's `BAD_PATH` (`0x2000`). `--rec world:4874` reads `bad` 15 on both sides through
4414. So **ours acted**: it cleared three bits that theirs kept. `blocked` agrees (4).

**Which side acted, and where.** A probe behind `RON_PROBE_5216` (`39ecbed81`, `f74d1ce82`; reverted whole by
`6a7511b28`) printed every change to the three tiles' bits with its call chain. On the tick that makes 4415,
`nuke_do_damage` → `damage_building` → `close_building_for` → `mask_building` unmasks who=2's building 2021
(type 3, footprint corner (56, 220)), and `World::set_blocked_at(t, false)` on its top row clears the three
tiles above it. They had taken the bit on 1690 from who=2's Dock 2023 (corner (54, 214), 4 by 4), whose water
apron reaches row 220 (`mask_dock_water`, TRANSPORT §5.4).

**The rule, read.** `BuildType::mask_me@006312a0`'s footprint walk calls `set_blocked_at(…, param_4)` only where
the template byte is 1. Its other arm calls `set_blocked_at(…, 0)` only under `param_4 != 0`, on the mask. So the
unmask unblocks the template's blocking tiles alone. The top row of 2021's template does not block, so theirs
never unblocks it, and `set_blocked_at`'s neighbour arm never reaches row 219. Ours unblocked every footprint
tile, and each open tile's unblock cleared the neighbours that had no blocked neighbour left.

**The build**: `Sim::mask_building`'s unmask arm (`crates/sim/src/cities/city.rs`) calls `set_blocked_at(t,
false)` only where `BuildType::blocks(u, v)`.

- `print_ranges … run2416/map-18 4411 4665`: **0 ranges differ**.
- **Test** `an_unmask_unblocks_the_template_s_blocking_tiles_alone` (sim, `cities_tests.rs`): a Granary with an
  open top row, a `BAD_PATH` set above it, then a close; the bit and its cell's `bad` stand. **Mutation**
  (`tools/mutate.py`, the predicate made `true`): `mutation: held — zsh exited 101`, on the apron assertion.
- **Score**: row 103 world 4,415 → 6,583. Units and guys still part on 6584, the rest unmoved.
  `TWENTY_THIRD_SCORES[5].moved` is re-pinned by `repin_held.py --row 103 --write`. The twenty-third joins
  `SPENT` at this leaf.

**What is not established.** The next parting is world on 6583, one state ahead of units and guys on 6584; run2416
does not reach it. The unmask's other per-tile writes were not compared: theirs clears the object field only when
it reads 3, and ours zeroes it.

## 97. Parity held out, twenty-third, row 123 from 2502: a research the script cannot make pushes no group (item 5217)

**The word**: row 123 (Great Lakes from the fourth age, run2411, to 24,000) parted on groups on 2502 (ours
4055046456, theirs 4056095033), then on units on 2778. **The take**: run2417 (`RUNS.md`), every line's ranges from
2498 to 5000.

**The value diff on 2502** (`print_ranges … item5212-row123-24000.rcx run2417/map-14 2498 2502 --all`): 2499 to
2501 agree. On 2502 one range parts: range 654, groups record −1, `last_group[0]` ours 256, theirs 257. That is
who 4 (the Goths, a computer player, tribe 12) on pool slot 0 in ours and slot 1 in theirs. Every slot record
agrees (`--rec groups:-1`). On tick 2501 who 4 seats two one-building groups. Its building `4/2005` goes into slot 0,
which was empty. Its other producer `4/2007` goes into slot 1, which held the building group {`4/2000`} (stamp
1701). The swapped `last_group` is the whole parting until 2778. Then who 4's next unit push (unit slot 46,
`TypeIndex` 71) takes the open slot that is not `last_group`: slot 1 in ours and slot 0 in theirs. So the slot
records, unit 46's `group` (257 against 256) and everything after them part there.

**Which side acted.** Ours: a probe on every push (`RON_PROBE_5217`, reverted whole) names four calls from who 4's
scripts on tick 2501, each through `action_queue_up`:

| call | building | asks | push | `last_group` after |
|---|---|---|---|---|
| `research_tech_with_cost` | `4/2005` | tech 557 | {2005} | slot 0 |
| a train | `4/2007` | unit type 52 | {2007} | slot 1 |
| `research_tech_with_cost` | `4/2005` | tech 558 | {2005} again | slot 0 |
| `research_tech_with_cost` | `4/2005` | tech 558 | equal, reused | slot 0 |

The builds line agrees, so 558 queues on neither side. Ours' `queue_tech_with` refused it after the push. Theirs
ends on slot 1, which is the train's push, so theirs makes neither of the last two pushes.

**The rule, read.** `ScenarioFuncSet::research_tech_with_cost@009ee700` calls `Group::add`, `Groups::push_group` and
`Group::action_queue_up` only when `BuildData::can_queue` passes. `can_queue@0062da00` asks the price, then
`could_queue@0062da50`. That asks vslot `+0x198` first, which is `BuildData::can_make@0062db10`
(`vtables.txt`). `can_make` refuses on `BuildTypeData::queue_here` or `LeaderData::type_avail(t, 1)` before its
tech arm. 558 is not available while 557 is only in research. Ours' research path asked the price, `researching`
and the queue's room, but not `can_make`'s two terms.

**The build**: `Sim::tech_makeable_at` (`crates/sim/src/cities/queue.rs`) is those two terms. `queue_tech_with`
already asked them, and now does so through this function. The research path
(`crates/sim/src/ai/ai_host.rs`) asks it before its push.

- `print_ranges … run2417/map-14 2498 5000`: **0 ranges differ**. Units on 2778 followed from the slots.
- **Test** `a_script_s_ask_for_a_tech_past_one_in_research_pushes_no_group` (sim, `cities_tests.rs`), with its
  control: with the prerequisite held, the same ask queues and moves `last_group`. **Mutation**
  (`tools/mutate.py`, the term dropped from the research path): `mutation: held — zsh exited 101`.
- **Score** (`the_twenty_third_held_out_games_score_as_pinned_rows_123_and_143`, 185 s): row 123's groups 21,174
  → 21,999 agreeing (first 2502 → 21999) and units 21,480 → 21,913 (first 2778 → 21913). The row's first parting
  moves 2502 → 21913, units, with guys and world on 21914. Row 143 unchanged. Re-pinned with `repin_held.py --row
  123 --write`.

**The next word, 21913**: units, then guys and world on 21914. run2417's ranges end at 5000, and no take on disk
covers 21913. A ranges take from 21909 is the next word's first act.

**What is not established.** The train path (`train_unit*`, `ai_host.rs`'s other `action_queue_up` callers) was
not read against `can_make` here. Its push on 2501 is the one both sides make. Whether it asks `type_avail` before
its push, as `research_tech_with_cost` does, is unread.

## 98. Parity held out, twenty-third: row 63 from 8691, a closed army halts only a record that still names it (item 5222)

**The word**: row 63 (East Indies from the fifth age, run2408, closed by the original on 9829) parts on groups
alone on 8691, after item 5220 (§95). run2415 holds every line's ranges from 7271, so no take was booked.

**The value diff on 8691** (`print_ranges … item5212-row063-24000.rcx run2415/map-18 8689 8691 --rec groups:196
--all`): 8689 and 8690 agree. On 8691 one range parts:

| record | field | ours | theirs |
|---|---|---|---|
| groups 196 (who 3, pool slot 4; `army` −1, `num` 0, `stamp` and `think_frame` 8588, `order_num` 1, `facing` 1) | `form` | −1 | 0 |

Every other field of the record agrees on all three states. The record was emptied on 8588 and holds no member, so
no unit or building is named.

**Which side acted: ours.** A probe on `Sim::gstate_mut` (`#[track_caller]` and a backtrace, reverted whole) printed
one write to the record on the tick from 8690: `armies_process_all → army_process → close_army →
action_halt_steps → set_form` (`halt_view.rs`), on who=3 army slot 1, whose group list is empty and whose record is
`unlinked`. Theirs wrote nothing.

**The term.** `Army::close@006f8ea0` loops over the army's groups (`+0x54`, count `+0x96`). For each, it asks
`groups[i].army` (`GroupData +0x8`) `== this->+0x2` (the army's number) before it writes −1 there and calls
`Group::action_halt(g, 0)`. `action_halt@0070d0c0`'s first write on a unit group (`+0x49` clear) is `form` (`+0x10`)
−1. Record 196's `army` already read −1 on both sides, so theirs passed it by. Ours' `close_army` halted the army's
record on every close. **The build**: `close_army` halts only when `!group.unlinked`, which is this crate's
"the record names this army" (`GroupState::unlinked`; a claim in `send.rs` relinks it). `docs/ARMY.md` §22 already read the
predicate; the crate had not built it.

**Diff-backed**: `print_ranges … run2415/map-18 8686 8700` prints 0 ranges differ (1 before the build). The score
(`the_twenty_third_held_out_games_score_as_pinned_rows_43_and_63`): row 63's groups `agreed` 9,450 → 9,455, and its
first parting moves 8691 → 9455 (ours 481443234, theirs 3096133032). Units still part on 9455 and guys on 9485; nine
lines stay whole to 9829. Re-pinned with `repin_held.py --row 63 --write`. The killer is
`a_closed_army_halts_only_a_record_that_still_names_it`.

**What is not established.** An army that lists no group (`+0x96` 0) halts nothing in theirs. Ours still halts its
own record there when that record is linked with no pool slot. No capture has been read for that case.

## 99. Parity held out, twenty-third, row 123 from 21913: a unit holding fire searches on duty (item 5221)

**The word**: row 123 (Great Lakes from the fourth age, run2411, to 24,000) parted on units on 21913, then on guys
and world on 21914. **The take**: run2419 (`RUNS.md`), every line's ranges from 21909 to the game's end.

**The value diff on 21913** (`print_ranges … item5212-row123-24000.rcx run2419/map-14 21911 21913 --all`): 21911
and 21912 agree. On 21913 two units part:

| record | field | ours | theirs |
|---|---|---|---|
| `5/48` (Arquebusiers, `TypeIndex` 98, land; group 321; `unit_masks` `0x40004`; `stance` 5) | `near_o`, `near_who` | −1, −1 | 20, 2 |
| `5/48` | `orders.count`, head | 1, `ATTACK_TO` (2) | 2, `ATTACK` (10) over the same `ATTACK_TO` |
| `5/48` | `orders_x`, `orders_y` | (61320, 49128) | (61416, 34968) |
| `2/20` (Citizen, `TypeIndex` 50) | `targeted` | 0 | 1 |

**Which side acted: theirs.** A probe on the walk (`RON_PROBE_5221`, four commits reverted whole) printed `5/48`'s
orders and its think. Its attack on who 0's building 2007 ended on the tick to 21912, so on 21912 it is idle with
no orders, `idle` 1. Its first idle think joins the army (`think_attack_join_army`), which issues the
`ATTACK_TO` (61320, 49128) on both sides. Then ours skipped the search: the unit's combat stance is `HoldFire`
(the dump's `stance` 5 on both sides), and both the think arm's gate and `find_melee_target_as` refused it there.
Theirs searched and took `2/20`, `QUEUE_FIRST` above the attack-move.

**The rule, read.** `Unit::find_melee_target@005ff9c0`'s `get_combat_stance() > 4` refusal sits at
`LAB_005ffbb2` (`:98`–`101`). A call whose `param_3` (`cavarch`) is 0 reaches it only through `LAB_005ffba3`
(`:92`–`93`), when `Unit::on_duty@005fff70` answers 0. That holds for a captain and for a follower whose
captain's target fails. `on_duty` answers 1 for a combat-role type whose activity is an `ATTACK_TO`, a patrol, a
guard, a `GROUP_ATTACK_TO` or a `GROUP_PATROL`. The cavalry archer's call goes to the refusal straight.
`Unit::think_attack@005f5a80`'s head asks the stance (`:36`–`61`) only of a unit without `unit_masks & 0x40000`.
So a computer's unit holding fire, sent on its army's attack-move, still searches.

**The build**: `Sim::melee_search_held` (`crates/sim/src/combat/fight/acquire.rs`) is the refusal:
`HoldFire && (cavarch || !on_duty)`. `find_melee_target_as` asks it. The think arm (`crates/sim/src/orders/think.rs`,
`think_past_gate`) holds a human's unit at `HoldFire` as before, and a computer's unit only where
`melee_search_held` answers yes. That gate covers both the siege shortcut and the search.

- `print_ranges … run2419/map-14 21911 24000`: 21913 agrees on every line; the first range parts on 21914.
- **Test** `a_unit_holding_fire_searches_on_duty` (sim, `combat/fight/tests.rs`): at `HoldFire`, on an
  attack-move the search takes the foe; idle, it takes nothing; with `cavarch`, on duty, it takes nothing.
  **Mutation** (`tools/mutate.py`, `on_duty`'s exemption dropped): `mutation: held — zsh exited 101`, the killer
  alone.
- **Score** (`the_twenty_third_held_out_games_score_as_pinned_rows_123_and_143`, 184 s): row 123's units 21,913
  → 21,914 agreeing and world 21,914 → 21,915. The row's first parting moves 21913 → 21914, units and guys.
  Re-pinned with `repin_held.py --row 123 --write`. Past the leaf, builds 21,936 → 21,933 and goods 23,295 →
  23,171 agree for fewer states, and cities 21,936 → 21,976 for more.

**The next word, 21914**: units and guys, then world on 21915. `print_ranges … run2419/map-14 21911 24000` prints
three units on 21914, none walked back:

- `5/48`: theirs holds three orders with an `EXPLORE_TO` (3) at the head, to (61176, 33288). Ours holds the
  `ATTACK` on `2/20` at its head. `path.length` is 17 ours and 18 theirs.
- `0/26` (Citizen, `TypeIndex` 50, unit slot 549): its move's `dest` and `off` read (47160, 504) and (312, 504)
  ours, against (46968, 312) and (120, 312) theirs.
- `7/23` (`TypeIndex` 52): the figure's `end_time` 70 ours and 30 theirs, `cur_anim` 30 and 29.

`5/48`'s is a holding-fire unit's attack on a target out of range. It is the nearest to this leaf.

**What is not established.** `think_attack_merchant`'s gate (`crates/sim/src/ai/army.rs`) still refuses
`HoldFire` whatever the duty; no merchant at `HoldFire` has been seen. `find_melee_target`'s cloak arm beside the
stance refusal (`leader_flags & 4`, `is_cloaked`; `:102`–`119`), which `on_duty` skips too, is not built.

## 100. Parity held out, twenty-third: row 103 from 6583, a Transport Galleon's leading column is set in ours alone (item 5219, the first act)

East Indies, the seventh age's start, run2410, `item5212-row103-24000.rcx`. **The take**: run2420 (the pass of
2026-12-12), every line's ranges from 6579 to 12863. **No build: the first act landed alone, past 200 k** (DECISIONS
134 §9). The score is unmoved.

**The field.** World record 3412 is section 9's world cell 3412 = (82, 37) on the 90-cell-wide map: its collision
block (`WData +0x18`, `CollBlock`; `docs/COLLISION.md` §2, §26). `block.body` is the `BitMask<768>`'s bits at `+0xc`.
Unit cell `(x, y)` is bit `(x & 15)·16 + (y & 15)`. So bytes 2 and 3 are the cell's local column 1, which is unit
column x 1313, rows y 592 to 607. `0x0fe0` is rows 597 to 603.

**The value diff** (`print_ranges … run2420/map-18 6579 6584 --rec world:3412`; columns are the cell's local x 1 to 8):

| state | ours | theirs |
|---|---|---|
| 6582 | columns 2–8, rows 597–603 | the same |
| 6583 | columns **1**–7, a hole at column 5 rows 599–601 | columns 2–7, the same hole |

The 7×7 is who=5's `5/70` (unit slot 2294, `TypeIndex` 271, the Transport Galleon in `unitrules.xml`'s order;
`coll_size` 3). Its figure walks from unit cell (1317, 600) to (1316, 600) on the tick from 6582. The hole is
`5/102` (slot 2284, `TypeIndex` 58, the Shock Infantry, `coll_size` 1) stepping from (1316, 600) to (1315, 600).
Both sides clear the galleon's trailing column 1320. **Ours sets its leading column 1313 and theirs does not.**
Every unit, guy and death record on 6582 and 6583 agrees on both sides. On 6584 the column is the whole parting:
`5/102`'s next step west probes column 1313. Ours finds it set and records the galleon (`collide` 3, `collide_o`
70, `unit_masks |= 0x40`) and stops at (63131, 28832). Theirs walks to (63116, 28811).

**Ours' writer** (a probe behind `RON_PROBE_5219`, three commits reverted whole). On the tick from 6582,
`Sim::tick` → `process_unit` → `process_movement_on` → `coll_move(2294, (1317, 600) → (1316, 600))`. This is
the one-block form (§2.4). The set pass marks column 1313's seven rows.

**What the reading says theirs does.** `Guy::set_new_location@005d86f0` calls `CollCheck::move_unit@00682ad0`
with the same two cells and `coll_size` 3. Its one-block form runs the clear and set passes on one block, behind
one region test. So by the export, theirs sets column 1313 too. Then something clears it later in the tick, or
the call is not the one the export prints.

**Ruled out, each by the dump or the probe:**

- **The region gate.** Both units stand on tile (329, 150), mask `0x110` (not ocean). Their `get_tregion` is 8, and
  cell (82, 37) has region 8 (`region2` 1, flags `0x280`). `5/102`'s new tile (328, 150) is also region 8.
- **The order of the two units.** Either order leaves the same bits.
- **Another figure.** The guys line holds no figure within reach of column 1313 on 6582 or 6583 but these two.
- **A death's `clear_blocking`.** The deaths line agrees on 6582 and 6583. No record of who=5 is in the pool, and
  none stands within a disc of the column. Ours culls no record on that tick.

**The next act.** A packet at `RON_STATE_FRAME=6582`. Run `5/70`'s `Unit::process` and then `5/102`'s
(`step4.py --watch` on block (82, 37)'s 32 body bytes) to name theirs' last writer of column 1313. If both leave it
set, run the whole `Objects::process_all` (EMULATOR §8). The word stays row 103's world on 6583.

**What is not established.** Whether theirs ever sets the column on this tick. Why a one-block `move_unit` would
clear the trailing column and not set the leading one.

## 101. Parity held out, twenty-fourth: residue 13 on the Huge map with eight seats, declared, taken and pinned as found (item 5218)

**The rule** (DECISIONS 179 §4, 182 §3, 184 §6): the row rule's next at the Huge size, residue 13's eight rows, the
sixth battery's (rows 13, 33, …, 153: three Great Sahara, three Great Lakes, one Amazon Basin and one East Indies by
`MAP_STYLE`), again on `MAP_SIZE` 5 with §73's recipe: eight seats, the lobby's own two and the six nations of item
5100's Huge lobbies, four teams of two by place (0, 1, 0, 1, 2, 3, 2, 3), to 24,000 with the fifteenth's human. The
sixth battery played these lobbies on the small map with three seats; the original had not played any of them at
the Huge size with eight. Residue 13 has no ninth while `Start:` counts no row 173.

**The declaration is item 5218's first commit** (`84b9287b0`, pushed and named to the driver before any file; no
word changed the booked shape): `held_twenty_fourth.rs`, the twenty-third's file copied, so its line is
`held_out::line_of` (DECISIONS 184 §4); `TWENTY_FOURTH_EIGHTS` (the eighteenth's), `HELD_OUT_TWENTY_FOURTH` and
`TWENTY_FOURTH_HUMANS`, printed by `RON_HELD_OUT_PRINT=24` and held by
`the_twenty_fourth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats` (seen red under `tools/mutate.py` with the
teams `0, 1, 0, 1, 2, 2, 3, 3`: `mutation: held — zsh exited 101`, `row 13: the lobby the rule named, seated`).
Every row's lobby holds two seats of its own and takes all six additions; every row builds at 90 by 90 (no New
World) and gives the rule a human; none refuses. The lobbies' own computers are tribes 11, 8, 2, 11, 12, 11, 17 and
6; one row seats a tribe twice: row 93 two Goths (Alaric, the lobby's, and the third addition). The battery
`TWENTY_FOURTH` is `run2424 + k`, on `BATTERIES`, off `SPENT`, with its seam walk and an empty `FALLBACK` row;
`a_battery_s_rows_are_the_row_rule_s` holds it to residue 13 at the Huge size, and the Huge map's next is residue 8.
`repin_held.py` finds its rows by run (`REPLAYED`, 2424 to 2431), and `NEWEST` is the twenty-fourth's table.
`ORDINALS` names the twenty-fifth.

**As found, 6 of 8 whole** (`TWENTY_FOURTH_LINE` (0, 0) → (6, 8); runs 2424 to 2431, `docs/RUNS.md`; scored on the
trunk of the hour, `26f1388aa`). Each row's first parting, ours then theirs:

| row | map, start age | run | states | whole | first parting |
|---|---|---|---|---|---|
| 13 | Amazon Basin, 0 | 2424 | 24,001 | 12 | none |
| 33 | Great Sahara, 4 | 2425 | 5,853 (closed on 5852) | 12 | none |
| 53 | East Indies, 1 | 2426 | 24,001 | 1 (walls) | groups 9689 (3272890144, 607341395); units, guys, world 9815 |
| 73 | Great Sahara, 5 | 2427 | 5,031 (closed on 5030) | 12 | none |
| 93 | Great Lakes, 6 | 2428 | 7,475 (closed on 7474) | 12 | none |
| 113 | Great Lakes, 4 | 2429 | 5,629 (closed on 5628) | 12 | none |
| 133 | Great Sahara, 8 | 2430 | 20,236 (closed on 20235) | 1 (walls) | units, builds 7725 (units 1342319710, 2704480097); guys, world 7727 |
| 153 | Great Lakes, 0 | 2431 | 24,001 | 12 | none |

- **Six rows whole as found**: two to 24,000 (rows 13, 153) and four to the original's close (33, 73, 93, 113).
  Lines 74 of 96; reach 76 % of states, 100 % of the first 6,001. The Huge map's seven batteries read 1, 1, 4, 4,
  6, 4 and 6 of 8 as found, the eighteenth to the twenty-fourth.
- **Row 133 parts earliest**, units and builds on 7725, a Great Sahara game from the ninth age
  (`STARTING_TECHNOLOGY` 8); guys and world follow on 7727. Row 53, an East Indies game from the second age, parts
  on the groups line alone on 9689, units, guys and world following on 9815.
- **The game's end** (`GAME_END` (91, 92) → (94, 97); `ENDS` with run2425 and run2427 to run2430): rows 33, 73 and
  113 end on the original's tick, the human defeated (`defeated` 0x01, defeat type 0). Row 93 is whole on all
  twelve lines to the original's close on 7474 and not over in ours by it. Row 133 is over in ours on 14484
  against the original's close on 20235, the human defeated.
- **The strata** (`AS_FOUND_BY_START_AGE`): first-age (38, 61) → (40, 63), rows 13 and 153 whole; later-age (21,
  67) → (25, 73), rows 33, 73, 93 and 113 whole and 53 and 133 parted.
- **The takes' length and size.** Run2424 to run2431 ran 02:14 to 04:46 −05:00 on 2026-12-13, one at a time on lane
  1 with a 600 s stall limit, every one `success`; run2428 relaunched once on a page fault 55 s in, the rest at
  their first launch. The three that ran to 24,000 took 1,699 to 1,907 s; the five that closed early, 420 to
  1,513 s. The disk read 185 GB free at the first launch, 159 GB at the last.

**What is not established.** Whether the two parted rows part on one rule or two: no leaf is read before the last
pin (DECISIONS 170 §4). Why row 93, whole to the original's close, is not over in ours by it: the game-end walk
names the row and no reading has asked. The solves are in item 5218's journal. The seam walk (`held_seams`) was
not run, on 5126a's ground.

## 102. Parity held out, twenty-third, row 123 from 21914: a unit holding fire chases the attack it holds (item 5223)

**The word**: row 123 (Great Lakes from the fourth age, run2411, to 24,000) parted on units and guys on 21914, and
on world on 21915 (§99). **The take**: run2419 (`RUNS.md`), every line's ranges from 21909 to the game's end. No
new capture.

**The value diff on 21914** (`print_ranges … item5212-row123-24000.rcx run2419/map-14 21913 21914 --all`): 21913
agrees. On 21914 three units part:

| record | field | ours | theirs |
|---|---|---|---|
| `5/48` (Arquebusiers, `TypeIndex` 98, land, who 5's, `unit_masks` `0x40004`, `stance` 5) | `orders.count`, head `order.type` | 2, `ATTACK` (10) | 3, `EXPLORE_TO` (3) |
| `5/48` | `orders_x`, `orders_y` | (61416, 34968) | (61176, 33288) |
| `5/48` | `dest_angle`, `path.length` | 2104623104, 17 | −91684864, 18 |
| `0/26` (Citizen, `TypeIndex` 50, unit slot 549) | move `dest`, `off` | (47160, 504), (312, 504) | (46968, 312), (120, 312) |
| `7/23` (`TypeIndex` 52, unit slot 377) | figure `end_time`, `cur_anim` | 70, 30 | 30, 29 |

**Which side acted: theirs.** `5/48` stands at (61416, 34968) on both sides. Its `ATTACK` on the Citizen `2/20`,
which its search on duty took on 21913 (§99), is out of range. Theirs pushed the approach above it, an
`EXPLORE_TO` to (61176, 33288) `QUEUE_FIRST`. Ours dispatched the attack and returned without moving.

**The rule, read.** `Unit::do_attack@005f1b80` reads the combat stance once, at `:245`–`246`: a melee-and-ranged
type (`unit_flags & 0x400`) at STAND_GROUND (2) swaps the attack column and still calls `fight`. Every other path
reaches `LAB_005f2224`'s `fight(...)`. `Unit::fight@005fd4d0` calls `get_combat_stance` (vslot `+0xf4`) at
`5fe025` (`LAB_005fe021`) and drops the answer: the listing's next instruction overwrites `ecx` and never reads
`eax`. Its other stance reads are STAND_GROUND off duty (`:1055`, the refused chase) and DEFENSIVE (`:1103`, the
leash). So a unit at HOLD_FIRE (5) holding a non-mandatory `ATTACK` fights it, and out of range it walks to
`find_attack_pos`'s spot (`:1175`, `add_move_order(…, QUEUE_FIRST, …)`). The stance keeps a unit from *taking* an
attack: `target_opportunity@005fffc0`'s `== 5` (`:83`, `:470`) and `find_melee_target@005ff9c0`'s `> 4` (§99). It
never stops one already held. Before §99 no computer unit at HOLD_FIRE took a non-mandatory attack, so this
crate's refusal had nothing to refuse.

**The build**: `do_attack_fight` (`crates/sim/src/orders/attack.rs`) no longer returns at `HoldFire && !mandatory`.
That refusal sat in this crate since the first orders reading. Its comment cited `do_attack:225`–`244` and the
probe of `docs/COMBAT.md` §17, whose six units held mandatory orders, so the probe never tested the refusal.

- `print_ranges … run2419/map-14 21913 24000`: `0 ranges differ on states 21913..=24000`. `0/26` and `7/23` agree
  too, so their partings followed `5/48`'s.
- **Test** `a_unit_holding_fire_chases_the_attack_it_holds` (sim, `combat/fight/tests.rs`): a computer's combat
  unit at `HoldFire`, and at `Aggressive` as the control, holding a non-mandatory `ATTACK` out of range, takes the
  approach move above it in one `work`. **Mutation** (`tools/mutate.py`, the refusal put back): `mutation: held —
  zsh exited 101`; the killer is the only test that fails.
- **Score** (`the_twenty_third_held_out_games_score_as_pinned_rows_123_and_143`, 184 s): row 123 is **whole**.
  Every line agrees on 24,001 of 24,001 states, against `[21914, 21933, 24001, 23990, 23352, 21999, 21914, 21926,
  21976, 23526, 23171, 21915]` before. The row's first parting moves 21914 → none. Re-pinned with
  `repin_held.py --row 123 --write`.

**The next word**: none on row 123. The row is whole to the game's end.

**What is not established.** Whether a *human's* unit at HOLD_FIRE ever holds a non-mandatory attack: no capture
on disk shows one, and this item read none of the issuers. `do_move@005f7b30:68`'s
HOLD_FIRE arm (a fire-on-move type clears `+0xa2`) is read here and is not this item's.

## 103. Parity held out, twenty-third: row 103 from 6583, a missile's launch is the missile's whole `Unit::process` (item 5224, the first act)

East Indies, run2410, `item5212-row103-24000.rcx`. **The take**: run2423, a packet at logger frame 6582. **No build:
the first act landed alone, past 200 k** (DECISIONS 134 §9). The score is unmoved.

**Theirs sets the column too, and a later call clears it.** `step4.py --entry 6ed2a0 --then 6ed430 --then 732700
--then 6f3b00 --then 65dce0 --then 65db70 --watch 3e9cce7c+0xc:32` watches block (82, 37)'s body (the block at
`GameAccess::world` `0xc06188` → `+0x134` cell `(37·90 + 82)·0x1c` → `+0x18`). At instruction ~5.76 M the Transport
Galleon `5/70`'s `move_unit((1317, 600) → (1316, 600), 3)` clears column 1320 and sets column 1313's rows 597 to 603,
as ours does (§100). At ~6.26 M the Shock Infantry `5/102` punches its hole. At ~8.93 M a third `move_unit` clear pass
writes 0 over columns 1312 and 1313: `(1306, 601) → (1376, 544)`, size 7.

**That call is a birth into a reused slot** (`docs/COLLISION.md` §23). `--hook 5f8d20` names it:
`Objects::init_unit` → `Unit::init` → `Unit::set_new_location(66072, 26136, 1, 1)` → `Guy::set_new_location`, for
who 5's new `5/84`, a Battleship (record 299, `TypeIndex` 349, `coll_size` 7). The reused guy 0 (`0x3eb9faec`) still
holds its last occupant's point, (62691, 28858) = unit cell (1306, 601). Its 15×15 clear reaches column 1313. Ours
makes the same rebirth move (`add_unit` → `coll_rebirth`) from the retained `movement.body.pos`.

**The value diff** (a probe behind `RON_PROBE_5224`, three commits reverted whole):

| | the old `5/84`'s figure at the rebirth | unit cell | the clear's columns |
|---|---|---|---|
| ours | (62592, 28800) | (1304, 600) | 1297 to 1311 |
| theirs | (62691, 28858) | (1306, 601) | 1299 to **1313** |

**The old `5/84` is a Nuclear Missile** (record 265, `TypeIndex` 315), the silo's on 6312. Ours' launch, for every
missile in the window (6312, 6457, 6459, 6561, 6581): `come_out` puts unit and figure on the silo's point, then
`work` → `do_air_attack_ground` → `plane_air_physics` moves the unit (+75, +34) and the missile fires and dies in the
same call. The unit ends on (62691, 28858) and the figure stays on the silo, (62592, 28800).

**Theirs' term.** `Build::do_missile_launch@00622670` ends `Unit::come_out(m, 0)` and then vslot `+0x9c` on the
missile. By `vtables.txt` that is `Unit::process`, not `Unit::work` (`+0x188`). `Unit::process@00610bc0` runs the
`+0x188` think and then `Guy::process` over the guy array, with no test between them (the dead arm item 1191 read,
`crate::units::process`). `do_air_physics` sets the point with `set_new_location(x, y, 0, 1)`, which writes guy 0's
`des` (`+0x5c`, `+0x60`) and not its point. So the figure walks onto `des` in the `Guy::process` after the missile's
death. Ours calls `self.work(u, frame)` (`crate::air::Sim::do_missile_launch`).

**The build, for the next item** (built by item 5226, the narrow form: §105). Make the launch's tail the missile's `process_unit`, or the narrow form: the dead
arm's figure step after `work`. The full form also runs the head's countdowns (`recharging`, `full`, `waiting`,
`healing`) and the phase checks before the think, as theirs does. Check `recharging` first: `do_air_attack_ground`
returns on it. Measure row 103 on both forms.

**What is not established.** Whether the guy's `Guy::move` lands exactly on `des` for the missile. Theirs' point
equals ours' unit point, which says it does on this frame. Whether the full `Unit::process` parts any other row's
missile.

## 104. Parity held out, twenty-third: row 63 from 9455, a transporting army whose search answers 0 musters on its city's cell (item 5225)

**The word**: row 63 (East Indies from the fifth age, run2408, closed by the original on 9829) parts on units and
groups on 9455 and on guys on 9485, after item 5222 (§98). run2415 holds every line's ranges from 7271, so no take
was booked.

**The value diff on 9455** (`print_ranges … item5212-row063-24000.rcx run2415/map-18 9452 9455 --rec groups:155`):
9452 to 9454 agree. On 9455 group record 155 (who 2, army 5, nine members) takes a new order (`order_num` 6 → 7,
`form_num` 6 → 9, `o_dist` 215 → 0) on both sides, to a different point:

| record | field | ours | theirs |
|---|---|---|---|
| groups 155 (who 2, `army` 5, `stamp` 9275) | `oy` | 36288 | 37824 |
| units 124 (slot 3678, type 136), 127, 139, 165, 178, 195, 204, 207, 208 (all who 2) | `orders_y`, `order.move.y` | 36312 | 37848 |

`ox` reads 20352 on both sides. The members' paths and `path.length` part after them. The units line has 49,116
ranges in ours and 49,102 in theirs: the paths' lengths differ.

**Which side acted: both, to different points.** A probe on `group_action_move_near` (a backtrace, reverted whole)
printed one move for the record on the tick from 9454: `armies_process_all → army_process → do_forming_steps →
group_action_move_near`, who=2 army slot 5, to (20352, 36288). `do_forming` projects the muster cell's centre
`num_groups × 0xc0` along the muster angle. Ours: cell (26, 47), centre y 36480, angle 0 (`step_along` subtracts the
cosine from y), one group, so 36480 − 192 = 36288. Theirs' 37824 is the same step from cell (26, 49): 38016 − 192.
So the muster cell parts by two rows, and the angle agrees.

**Where the muster comes from.** A second probe on the army (the same commit) printed its state on every frame. The
muster (26, 47) and angle 0 were written on 9415, inside `armies_emergency → army_process → do_transporting_steps →
find_muster_spot`. The army's target is city building 251 (who 2's own, cell (26, 48)). The search's friend arm
walked the city's chain. Building 305 (index 2038, type 27, cell (26, 46)) was damaged (284) and under attack
(`under_attack` 0x3), and no enemy was found near it. So the muster went on its cell, one row down: (26, 47), with
angle `find_angle(0, −1)` = 0. Every ring candidate around the army's cell (6, 56) was then out, and the search
answered 0. On 9454 the army is still marching, so step 4 of `Army::process` does not search again.

**The term.** `Army::do_transporting@006f4690:106`–`:122` reads the 0:
`+0x48`/`+0x4c` take `div_3_table[CityData::x >> 8]` and `[CityData::y >> 8]` (`+0xc`, `+0x10`, by the type record),
and `+0x4c` steps one row down, or up when it is on the world's last row (`world +0x4` − 1). `+0x50` (the angle) is
not written. City 251's cell is (26, 48), so theirs' muster is (26, 49) with the search's angle 0, which is the 37824
the dump prints. `docs/TRANSPORT.md` §8.2 already read this, and the emulated sweep's view
(`sweep/army_do_transporting.rs`) built it. The crate's `TransSim::muster_fallback` was a `seam!` no-op, on the
belief that the search's own muster could stand.

**The build**: `TransSim::muster_fallback` writes the city's cell, one row down (up on the last row), and leaves the
angle. The killer is `a_transporting_army_whose_search_answers_0_musters_on_its_city_s_cell`.
`tools/mutate.py` dropped the write: **held**, `zsh` exited 101 with that test the only failure (70 others in
`ai::army::` passed).

**Diff-backed**: `print_ranges … run2415/map-18 9450 9829` prints `0 ranges differ on states 9450..=9829` (125
on 9455 before the build). The score (`the_twenty_third_held_out_games_score_as_pinned_rows_43_and_63`): row 63's
`agreed` `[9455, 9830, 9830, 9830, 9830, 9455, 9816, 9830, …]` → `[9830; 12]`, and `first` empties. Before, units
parted on 9455 (ours 336196317, theirs 1065209407), groups on 9455 (481443234, 3096133032) and guys on 9485
(2385318976, 2058949624). **Row 63 is whole to the original's close.** Re-pinned with `repin_held.py --row 63
--write`.

**The other rows that enter the fallback.** The pass of 2026-12-12's seam walk (`pass-1212/seams-*.txt`) shows five
whole rows entering `muster_fallback`: 132 (on 7826), 40 (8419), 10 (5089), 30 (5341) and 105 (8379). On the built
tree their four score tests (`…_rows_112_and_132`, `…_rows_40_to_100`, `…_rows_10_and_30`, `…_rows_85_and_105`)
pass, and every one of the five rows still agrees on all twelve lines to its last state.

**What is not established.** Why the five whole rows agreed with the no-op has not been traced. Possibly the search's
muster already equals the city's cell + 1 there, or a later write covers it. The world's last-row arm is tested but
has no capture.

## 105. Parity held out, twenty-third: row 103 from 6583, the missile's process (item 5226)

East Indies, run2410, `item5212-row103-24000.rcx`. **No take**: §103's packet (run2423) named the term and both
sides' values, so this item built it first. **Score: row 103 6583 → 12136**, builds and leaders parting first there
(world 12141, units 12171). Ours' game no longer ends early on 16367: it is over on the original's own tick, 21684
after theirs' close on 21683, won by seats 4 and 6 (`won` 0x50, `defeated` 0xaf, victory type 1, defeat type 5).
`GAME_END` (91, 92) → (92, 92). The winners are ours' alone: no dump confirms them, because leaders part on 12136.

**The build.** `Sim::figures_after_work` (`crate::units::process`) is `Unit::process@00610bc0`'s tail after the
`+0x188` think, the guy loops with their dead, inside and on-map arms, moved out of `process_unit` unchanged.
`Sim::do_missile_launch` (`crate::air`) now calls it after `work`, because `Build::do_missile_launch@00622670` ends on
vslot `+0x9c`, which is `Unit::process`. So the missile that fires and dies in its think still takes `Guy::process`
on the dead arm. Its figure, which `come_out` stood on the silo, walks to the `des` its flight wrote.

**The value diff, on 6583.** Battleship `5/84` is born into the old Nuclear Missile's slot. The reused guy 0's point
at the rebirth is (62691, 28858) on both sides. Ours stood at (62592, 28800) before this item. The rebirth's clear,
size 7 from unit cell (1306, 601), now reaches column 1313 of block (82, 37) as theirs does, and the world line agrees
on 6583.

**The killer.** `the_launched_missile_s_figure_walks_to_its_unit_after_it_dies` (`crate::air::airbase` tests) puts
the dead missile's `movement.body.pos` on its unit's point. `tools/mutate.py` dropped the launch's call to
`figures_after_work`, and the killer failed with the figure on the silo's point, (9984, 12288) against the unit's
(10049, 12326).

**What is not established.** This item built the head-less form: the guy loop after the think, but not
`Unit::process`'s head before it. The head covers the countdowns (`recharging`, `full`, `waiting`, `healing`), the
spells, attrition, the `NOT_FIRING` clear and the cloak. Theirs runs it at the launch, ahead of the think, so a
missile with `recharging` 1 at its launch would fire on that frame in theirs and not in ours. No capture shows such a
missile, and the head would need `process_unit`'s attrition events routed out of a building's process (5226a).
~~Row 103's new parting on 12136 is unread. run2420's ranges reach 12863.~~ Read and built by item 5227: a Chinese
assimilation sets a Major City to a Town (§106).

## 106. Parity held out, twenty-third: row 103 from 12136, a Chinese assimilation's Town (item 5227)

East Indies, run2410, `item5212-row103-24000.rcx`. **No take**: run2420's ranges reach 12863 and named the leaf.
**Score: row 103 12136 → 15424**, units and world parting first there (guys and ammo 15433, leaders 15437, builds
and cities 15443, goods 16504; items whole). Ours' game still ends on 21684.

**The leaf.** `print_ranges … run2420/map-18 12132 12136 --all`: 12132 to 12135 agree. On 12136 two records part.
Builds record 2036 is who 1's (Wu Di, Chinese, tribe 14) city building at (58464, 29280), founder 5, `up_who` 5: a
Major City (`METROPOLIS`, 416) on 12135 on both sides. On 12136 its `type` reads 415 (`TOWN`) in theirs and 416 in
ours, and `gpiece` 56629 against ours' 50825. Leaders record 1 (who 1) parts at bytes 6884/6886 (theirs 1, 0; ours
0, 1) and 21848/21850 (theirs 1, 2; ours 0, 3): the per-type counts hold one Town more and one Major City less in
theirs. So theirs set the captured Major City down to a Town, and ours left it.

**The writer.** `City::assimilate@00738e90`, for an owner with tribe bonus `0xe` and `CHINESE_LARGE_CITIES`, hands
the city building's slot `+0x84` `(0x19f, 0)`. That is `Wall::set_type@00640da0`, which decrements the stats, calls
`SubObject::set_type@00662450` and increments them. Neither tests the current type: the type pointer is written and
the piece updated (`Wall::update_gpiece`). Ours' `town_up` (`crate::cities::city_views`) took the call only on a
Village, so a Major City assimilated by the Chinese kept its level.

**The build.** `town_up` now sets the Town on every city but a Town, whose own call changes nothing in theirs
(stats out and back, the same piece). With it, `print_ranges … 12134 12863` prints 0 ranges differing: every line
agrees to run2420's end, and the row's sums agree to 15423.

**The killer.** `a_chinese_assimilation_makes_a_major_city_a_town` (`crate::cities_tests`): a captured city set to
the Major City and assimilated reads the Town for a Chinese taker and stays the Major City for any other.
`tools/mutate.py` put the Village-only guard back, and it failed (`mutation: held — zsh exited 101`).

**What is not established.** The Forbidden City (`0x213`) takes the same call and becomes a Town in ours now, as
the listing says it does in theirs; no capture shows a Chinese assimilation of one. `Build::activate`'s Chinese arm
(`crate::cities::activate`) keeps its own `!is(0x213)` test, which is that function's, not this one's. Row 103's
new parting on 15424 is unread, past run2420's ranges (12863): run2410 holds the row's sums alone there.

## 107. Parity held out, twenty-third: row 103 from 15424, a conquered leader's ground and roads (item 5231, the first act)

East Indies, run2410, `item5212-row103-24000.rcx`. **The take**: run2443, every line's ranges from 15420
(`RNG_FROM=15420`) to the original's close on 21683, under the tracer's cap (16.9 GB). It agrees with run2410,
run2416, run2420 and run2423 on every frame they share. **No score moved**: the session passed 200 k before a build
began (DECISIONS 134 §9). This section is the leaf and both builds the next item owes.

**The word, 15424.** `print_ranges … run2443/map-18 15420 15424`: 15421 to 15423 agree. On 15424, 19 ranges part,
on the units and world lines only. Leaders, builds and cities agree there.

| record | field | ours | theirs |
|---|---|---|---|
| units, who 6 `o` 161 (Flamethrower, TI 131, land; slot 3908; at (49066, 10348)) | `attrition` | 12 | 0 |
| the same | `unit_masks` | `0x84008e` | `0x84000e` (no `0x80`) |
| world cells 694, 971, 972, 1061, 1151, 1232, 1322, 1324, 1412, 1418, 1503, 1504, 1508, 1599 | `flags` | `ROAD` (`0x80`) set | clear |
| world `mask`, tiles from (256, 28) (the first 32 printed: x 251–288, y 28–56) | surface | `0x10` (road) | 0 |
| world `seen`, `seen3`, `wcoord_seen` | player bits | 6's (`0x40`) | 7's (`0x80`) added on 24 half-cells; 6's gone on others, `seen3` among them |

On 15423 both sides held the Flamethrower at period 12 with the mark set, and cell 694 with `ROAD`. So **theirs
cleared both**. Ours kept them.

**What happened on 15424, on both sides.** Leaders record 7 (who 7) reads `flags` 3 → 65 (alive bit `0x2` off,
`0x40` set) and `defeated_by` −1 → 6. Who 6 took who 7's last city, and who 7 fell to it. Builds record `7/2024`, a
Missile Silo (TI 520, city 2) at (49728, 5952), cell (64, 7), is handed over as `6/2078` (TI 520, `city` −1,
`up_who` −1). Cell 694 gains `CLOSED` (`0x2`) and its head becomes `6/2078`.

**The probe** (`RON_PROBE_5231`, committed alone and reverted whole) put ours' frame in order. First,
`capture_city(6, city 15, 7)` swaps the city building `7/2027` and seven members. Then comes `defeat(7, 0, by 6)`.
Its captor walk hands `7/2005`, `2010`, `2011`, `2020`, `2024` and `2039` to who 6 with `close_building_for(b, 0)`
and closes `7/2028` with reason 1. Each of these reaches `ring_roads(b, false)` with `city None`. The ring's third
arm ("otherwise, and in a city", `docs/ROADS.md` §3) needs a city, so it removes nothing.

**Build one: the order of `City::close`.** `City::close@00737550` clears `CityData +0x4` bit 0 (`:87`). It then calls
`Leader::lost_a_city` (`:88`), which reaches `defeat_by`'s captor walk. Only after that does it walk the
member chain and write each member's `+0x72` −1 (`:97`). So every building the defeat closes still holds its city.
`Wall::close`'s unmask (`mask_me(0, REGEN_SIMPLE)`) therefore takes the widened ring away (§13 of ROADS). The copy is
masked with `mask_me(1, 1)` (`6d2126`/`6d2128`; `REGEN_SIMPLE` is 1 by the PDB's enum). With its `city` −1, the copy
lays none. Ours' `close_city` (`crate::cities::city`) re-homes the members (`city = None`) **before**
`lost_a_city`. The build moves `lost_a_city` ahead of the member walk.

**Build two: a defeated owner's ground bleeds nothing.** On 15424 the Flamethrower's refresh is due: `o` 161 plus
frame 15423 is a multiple of 32. `Unit::process_attrition@005e11a0` returns 0 when the ground owner's leader flags
lack bit 0 or bit 1 (`:64`–`:69`), and who 7's bit 1 is off. Ours' `PlayerState::active`
(`crate::territory::attrition`) has no writer and is always `true`. The build sets it from the leader: seated, and
not `leaders.defeated`.

**What is not established.** Both builds are readings checked against this one frame. Neither is built or run.
Whether the fog planes' parting (who 7's bits added in theirs, who 6's `seen3` disc gone) follows from build one is
not read. The `--all` print caps each range at 32 entries, so the full road and fog footprints are unprinted.
Whether ours' capture reaches the defeat before the Flamethrower's `process` in the frame is not checked: build two
moves the units line only if it does.

## 108. Parity held out, twenty-fourth: row 133 from 7725, a repair search keeps my own buildings alone (item 5228)

**Row 133 moves 7725 → 9803** (units and guys first; world 12523, leaders 16772; builds, ammo, deaths, groups,
cities, items, goods and walls whole to the original's close on 20235), on run2433 (Great Sahara, age 8, the Huge
map with eight seats). Ours' game no longer ends on 14484. Re-pinned with `repin_held.py --row 133 --write`. Row 153
held as pinned.

**The value diff, 7725** (run2433, `print_ranges … item5218-row133-24000.rcx run2433/map-7 7721 7727`): 7722 to
7724 agree on every line. On 7725 units record 2 parts: who 3's Citizen `3/2` (unit slot 21, `TypeIndex` 50, land),
at (23688, 25752). Through 7724 both sides hold one `BUILD_AT` (6) on its SAM site `3/2110` (`TypeIndex` 525),
which finishes on 7725 (`job_counter` `0x40000000` on both sides). Then:

| field | ours | theirs |
|---|---|---|
| `orders.count` | 2 | 1 |
| `order.type` | 1 (`MOVE_TO` to (33000, 27384)), then 13 (`REPAIR`, `ox` 2057, uid 132) | 7 (`GATHER`, `ox` 2030, uid 47) |
| `unit_masks` | 263178 (`0x4040a`) | 262154 (`0x4000a`) |
| `gather_down` | −1 | 194 |
| builds record 2030 `gather_down` | 194 | 2 |

`3/2030` is who 3's Mine (`TypeIndex` 419), `3/2057` its Temple (437, 2106 of 2106 hits, `damage` 0). Cities record
24's `gatherers` parts on 7726 (1 ours, 2 theirs).

**Which side acted: ours.** A probe behind `RON_PROBE_5228` (`43e80f9f0`, reverted whole by `5ef41c6dd`) printed
every `find_repair_spot` find of the game. On the tick that makes 7725, `3/2` finds **who 1's** `1/2057` (type 426,
`damage` 2, `flags` 0x17, at (24480, 26592)). §77's rule then read that number as its own Temple `3/2057` and
swarmed a repair there. This is the game's only find on another player's building.

**The listing.** `Unit::find_repair_spot@00604320` pushes search 1 (`6043c9`) to
`ObjectsData::find_any_building@00659ca0`. The circle arm asks `Search::valid_search@0067daa0` with `ecx` the
candidate's owner (`659e44`) and the search and searcher on the stack. Its jump table's first entry (`67db90` →
`67daca`, `SEARCH_FRIENDLY = 1` in the PDB's `SearchIndexBH`) is `cmp ecx, esi`: 0 unless the owner is the searcher.
The list arm calls the same predicate. So `find_repair_spot` never finds an ally's building, and §77's mapping is a
misreading. `FILTER_DAMAGED` (`67dda2`) is vslot `+0xc` (`is_active`), `WallData::is_active` (`flags & 4`) and
`damage != 0`, as built. Theirs found nothing on 7725 and `think_peasant` went on to the gather arm.

**Built.** `Sim::find_repair_spot` (`crates/sim/src/orders/jobs.rs`) keeps my own buildings alone, and the ally
mapping with its `SEAM` is gone. **Test**: `an_ally_s_damaged_building_is_no_find` (sim,
`orders/all_gathering_tests.rs`; it replaces §77's): an ally's damaged `2/2057` is no find and my undamaged
`1/2057` takes no order; my own damaged one is repaired.

**After.** `print_ranges … 7721 13000` (the record ends at 12748): 37 ranges differ, none before 9803. On 9803 who 2's
two figures of `TypeIndex` 301 (unit slots 4089 and 4124) part on `guy.last_z` (1882 ours, 1857 theirs; 2302 ours,
2285 theirs). World `seen`, `seen3` and `wcoord_seen` part on 12523 to 12533. The twentieth's rows 10 and 30 (§77's
row) hold as pinned.

**Diff-backed**: the gather on 7725 and the row to 9803; row 30's idle citizen under the corrected rule.
**Listing-backed**: `valid_search`'s first arm, which the crate already read so at `air.rs` and `cities/rally.rs`.

**Not established.**
- The next word, 9803: `last_z` on two who 2 figures of `TypeIndex` 301. It is not read here.
- Which of `think_peasant`'s later arms gave theirs' `GATHER` on the Mine is not read. Ours' agrees on every line
  after the fix.

## 109. Parity held out, twenty-fourth: row 53 from 9689, a record `Army::init` takes over still names its army (item 5229)

East Indies, the second age's start, run2426 (24,001 states), `item5218-row053-24000.rcx`. **The take**: run2434,
every line's ranges from 9685 (`RNG_FROM`) to the tracer's 20 GiB cap. **Score: row 53's groups 9689 → 9814**; the
other eleven lines stand (units, guys and world 9815). The twenty-fourth is in `SPENT` from item 5228's leaf, landed
beside this one.

**The leaf.** `print_ranges … run2434/map-18 9686 9689`: 9686 to 9688 agree. On 9689 three ranges part, all in
`id..march`. Group records 411, 420 and 423 (who 6) read `army` 13 in theirs and −1 in ours. Every other field
agrees, and so does each record's list: 411 holds unit 67, 420 holds 141 and 423 holds 186. Each is a one-unit
group stamped 9688. Record 422 (unit 200) reads `army` 13 on both sides.

**Which side acted.** A probe on ours' `pool_slot_for` and `army_add_unit`, committed and reverted whole
(`780c7151b`, `56b158ceb`), showed who=6's 125-unit army 8 breaking up on 9688. Each idle unit calls
`Unit::add_to_army@005f7740` from `do_idle`. Units 67, 141, 186 and 200 each find no local army, and with all
sixteen slots valid `Armies::init_army` takes the one with the fewest units, which is army 13 each time. Each join
finds army 13 just re-initialised (`pool None`, no units) and pushes a fresh record: 67 to 411, 141 to 420, 186 to
423 and 200 to 422. Both sides make the same records with the same members. They part only in what the record
remembers.

**The term.** `Army::init@006f9000` writes the army's own fields (its `+0x54` list to −1 and `+0x96` to 0) and
touches no group. The record's `army` (`+0x8`) therefore keeps the number `Army::add_group@006f8c00` wrote. Only
`Group::clear`, `Army::close` (on a record that names it) and `Army::remove_group` write −1. Ours derived a record's
`army` from the army holding it, and a seat `army_init` orphaned printed −1. `Object::get_army@00649d70` asks
`Army::member` on the army's own list, so the stale number moves no membership. Units 67, 141 and 186 are in no army
on either side.

**The build.** `army_init`'s takeover arm keeps the army's number on a linked record's
`GroupState::names`. The groups image prints a pushed seat's `names` (`crate::checksum::groups`). A linked equal
push clears it (`army_add_unit`'s equal arm), because `add_group` writes the link. With it, `print_ranges …
9686 12000` reads groups whole to 9813.

**The killer.** `a_record_army_init_takes_over_still_names_the_army` (`crate::ai::army::tests`) fills the sixteen
slots one unit each and re-inits the last. The old record keeps its member and reads the army, and the unit is in
no army. Under `tools/mutate.py`, dropping the `names` write failed it: `mutation: held — zsh exited 101`, the
killer the only red of `ai::army::`'s 72.

**What is not established.** `Groups::copy_group@006fa690` leaves `army` too (`docs/GROUPS.md` §3.2), so a
non-army push into a slot an orphan held keeps the old number in theirs. Ours' `GroupState::copied` clears `names`,
and no capture has shown that case. **The next parting**, groups 9814: on 9813 who=6 pushes record 414 (slot 30,
army 8's old record) for one unit. Theirs reads `army` 9 and ours 11, so the join takes a different army. It is
unread; run2434's ranges cover it.

## 110. Parity held out, twenty-fifth: residue 8 on the Huge map with eight seats, declared, taken and pinned as found (item 5230)

**The rule** (DECISIONS 179 §4, 182 §3, 184 §6): the row rule's next at the Huge size, residue 8's eight rows, the
seventh battery's (rows 8, 28, …, 148: four Great Sahara, three East Indies and one Great Lakes by `MAP_STYLE`), again
on `MAP_SIZE` 5 with §73's recipe: eight seats, the lobby's own and item 5100's Huge additions, four teams of two by
place (0, 1, 0, 1, 2, 3, 2, 3), to 24,000 with the fifteenth's human. The seventh battery played these lobbies on the
small map with three seats; the original had not played any of them at the Huge size with eight. Residue 8 has no ninth
while `Start:` counts no row 168.

**The declaration is item 5230's first commit** (`15887c14f`, pushed and named to the driver before any file; no word
changed the booked shape): `held_twenty_fifth.rs`, the twenty-fourth's declared file copied, so its line is
`held_out::line_of` (DECISIONS 184 §4); `TWENTY_FIFTH_EIGHTS` (the eighteenth's), `HELD_OUT_TWENTY_FIFTH` and
`TWENTY_FIFTH_HUMANS`, printed by `RON_HELD_OUT_PRINT=25` and held by
`the_twenty_fifth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats` (seen red under `tools/mutate.py` with the teams
`0, 1, 0, 1, 2, 2, 3, 3`: `mutation: held — zsh exited 101`, `row 8: the lobby the rule named, seated`). Every row's
lobby holds two seats of its own but row 108's melee, three (the human, Pericles and Ramesses II), which takes the last
five additions as the twentieth's row 110 did (§73's draft without `--seat 20`); every row builds at 90 by 90 (no New
World) and gives the rule a human; none refuses. The lobbies' own computers are tribes 8, 13, 16, 11, 17, 5 and 7, 13
and 3; one row seats a tribe twice: row 108 two Egyptians (Ramesses II, the lobby's, and Cleopatra, the sixth
addition). The battery `TWENTY_FIFTH` is `run2435 + k`, on `BATTERIES`, off `SPENT`, with its seam walk and an empty
`FALLBACK` row; `a_battery_s_rows_are_the_row_rule_s` holds it to residue 8 at the Huge size, and the Huge map's next is
residue 18. `repin_held.py` finds its rows by run (`REPLAYED`, 2435 to 2442), and `NEWEST` is the twenty-fifth's table.
`ORDINALS` names the twenty-sixth.

**As found, 7 of 8 whole** (`TWENTY_FIFTH_LINE` (0, 0) → (7, 8); runs 2435 to 2442, `docs/RUNS.md`; scored on the
trunk of the hour, `b2bcde487`). Each row's first parting, ours then theirs:

| row | map, start age | run | states | whole | first parting |
|---|---|---|---|---|---|
| 8 | Great Sahara, 0 | 2435 | 24,001 | 12 | none |
| 28 | East Indies, 6 | 2436 | 24,001 | 1 (walls) | units 5402 (362359608, 1744516323); guys 5403, groups 5404, world 5410 |
| 48 | Great Sahara, 1 | 2437 | 24,001 | 12 | none |
| 68 | East Indies, 1 | 2438 | 24,001 | 12 | none |
| 88 | East Indies, 2 | 2439 | 6,158 (closed on 6157) | 12 | none |
| 108 | Great Sahara, 1 | 2440 | 24,001 | 12 | none |
| 128 | Great Lakes, 0 | 2441 | 24,001 | 12 | none |
| 148 | Great Sahara, 0 | 2442 | 6,481 (closed on 6480) | 12 | none |

- **Seven rows whole as found**: five to 24,000 (rows 8, 48, 68, 108, 128) and two to the original's close (88, 148).
  Lines 85 of 96; reach 88 % of states, 98 % of the first 6,001. The Huge map's eight batteries read 1, 1, 4, 4, 6, 4,
  6 and 7 of 8 as found, the eighteenth to the twenty-fifth.
- **Row 28 parts alone**, units on 5402 in an East Indies game from the seventh age (`STARTING_TECHNOLOGY` 6), guys and
  groups the two states after, every line but walls by 6206. The solve (`tools/adler_solve.py` on 5402, item 5230's
  journal): `da 2475 db 21090`, no one- or two-byte fit; against the state before, no units record is new or gone and
  933 change.
- **The game's end** (`GAME_END` (96, 97) → (97, 99); `ENDS` with run2439 and run2442): row 148 ends on the original's
  tick, the human defeated (`defeated` 0x01, defeat type 0). Row 88 is whole on all twelve lines to the original's
  close on 6157 and over in ours on 6159, a frame past the tick, the human defeated.
- **The strata** (`AS_FOUND_BY_START_AGE`): first-age (40, 63) → (43, 66), rows 8, 128 and 148 whole; later-age (25,
  73) → (29, 78), rows 48, 68, 88 and 108 whole and 28 parted.
- **The takes' length and size.** Run2435 to run2442 ran 09:28 to 13:05 −05:00 on 2026-12-13, one at a time, run2435
  on lane 3 and the rest on lane 1, a 600 s stall limit, every one `success`; run2437 relaunched twice (a page fault
  5 s in, then a stall at 601 s), the rest at their first launch. The six that ran to 24,000 took 1,713 to 1,907 s; the
  two that closed early, 531 and 476 s. The disk read 149 GB free at the first launch; the chain stopped at the
  driver's 100 GB floor after run2438 (98 GB) and resumed on its word, each later tree compressed in place after it was
  filed (`archive_compress.py`, one named tree), 110 GB at the last.

**What is not established.** Why row 28 parts on 5402: no leaf is read before the last pin (DECISIONS 170 §4); the
solve names candidates, not the parting. Why row 88 is over in ours a frame past the original's close, with all twelve
lines agreeing to it: the game-end walk names the row and no reading has asked. The seam walk (`held_seams`) was not
run, on 5126a's ground.

## 111. Parity held out, twenty-third: row 103 from 15424, a conquered leader's ground and roads (item 5232, the build)

East Indies, run2410, `item5212-row103-24000.rcx`, scored on run2443's ranges (§107). **Both builds §107 named are
in, and each has a killer that fails without it.** Row 103: units 15424 → 15898. The row's first parting stays on
15424, on the world line alone, which now parts on the fog planes and nothing else.

**Build one: `City::close` defeats before it re-homes** (`crate::cities::city`, `close_city`). `City::close@00737550`
calls `Leader::lost_a_city` (`:88`) before its member walk writes each member's `+0x72` −1 (`:97`). Ours now does the
same. The defeat's captor walk closes each member the capture left (`NOT_CIVILIAN`, so `capture_city`'s member loop
skips it) while the member still holds its city. The close's unmask then reaches the ring's third arm and takes the
widened ring away (ROADS §3, §13). The walk after it re-homes only what the defeat left attached. Killer:
`a_last_city_s_close_defeats_before_it_re_homes_its_members`. A member with `NO_CITY | NOT_CIVILIAN` has its ring laid,
then its city is captured as the owner's last. The ring's far corner must lose its road surface. The mutation that
puts `lost_a_city` back after the walk fails it on that assertion.

**Build two: a defeated ground owner bleeds nothing** (`crate::territory::upkeep`, `attrition_for`).
`Unit::process_attrition@005e11a0:64`–`:69` exempts a unit when the ground owner's `leader_flags` lacks bit 0 or bit 1.
`PlayerState::active` had no writer (§107). It is now derived at the read from `!leaders.defeated`, because every slot
this crate holds is seated (the checksum's own `leader_flag_words` emits bit 0 for every seat and bit 1 for the
undefeated). Killer: `a_defeated_owner_s_ground_bleeds_nothing`. A unit stands on a rival's ground and takes a period
until the rival is defeated, then is exempt `NoOwner` and bleeds nothing for 600 frames. The mutation that drops the
derivation fails it. `docs/ATTRITION.md`'s check 4 is amended in place.

**The value diff, 15424.** `print_ranges … run2443/map-18 15420 15424 --all` on the built tree prints 3 ranges, where
the base printed 19:

| record | field | ours | theirs |
|---|---|---|---|
| units, who 6 `o` 161 (Flamethrower, TI 131, land) | `attrition`, `unit_masks` | 0, `0x84000e` | the same (base: 12, `0x84008e`) |
| world cells 694 … 1599 (14), and the road tiles from (256, 28) | `flags`, surface | `0x4002`, plain | the same (base: `ROAD`, road) |
| world `seen` (range 8125) | bytes 1003, 1004, 1182, 1183 | `0x40` | `0x00` |
| the same | bytes 1009–1015, 1188 … | `0x40` | `0xc0` |
| world `seen3` (range 8127) | bytes 1368–1374, 1548–1552 … | `0x40` | `0x00` |
| world `wcoord_seen` (range 8128) | bytes 231, 320, 409, 410 | `0x40` | `0x00` |
| the same | bytes 234–237, 323, 328, 412, 419 … | `0x40` | `0xc0` |

**The score** (`the_twenty_third_held_out_games_score_as_pinned_rows_83_and_103`, re-pinned with `repin_held.py --row
103`): units 15424 → 15898, builds 15443 → 15903, ammo 15433 → 15898, deaths 15444 → 15945, groups 15438 → 15907,
guys 15433 → 15898, leaders 15437 → 15898, cities 15443 → 15907, goods 16504 → 17123. The world line stays on 15424,
and its sum there moves (ours 2599952715 → 4165080299; theirs 3933564186). No line becomes whole, so the held-out line
does not move.

**The next leaf: the fog on a defeat.** On 15424, theirs adds who 7's bit (`0x80`) on some `seen` and `wcoord_seen`
cells. On others, nearby, it drops who 6's (`0x40`), and it drops who 6's whole `seen3` disc round bytes 1368–1552.
Ours keeps who 6's and adds none of 7's. Who 7 is defeated on the frame. Who 6 hands over who 7's buildings, and
closes `7/2028`. A building's close and its copy's activation both move vision. The writer is §113's: the captured
Space Program's close resyncs.

**What is not established.** ~~What the fog's parting follows from~~ (§113: the close's resync). The bit-0 arm of build two, which no
unseated slot owns ground to reach. Neither killer runs on the original's frame. The row's diff backs both builds on
15424: the units line agrees past it, and the roads, flags and mask ranges are gone.

## 112. Parity held out, twenty-fourth: row 133 from 9803, a re-typed aircraft copies its height into `last_z` (item 5233)

**Row 133 moves 9803 → 12523** (world; leaders 16772). Units and guys are whole to the original's close (20,236
of 20,236), so the row's whole lines go 8 → 10. Re-pinned with `repin_held.py --row 133 --write`; read off run2433's
ranges, so no capture was taken.

**The value diff, 9803** (run2433, `print_ranges … item5218-row133-24000.rcx run2433/map-7 9800 9805 --all`): units
and guys records 55 and 215 part on `guy.last_z` alone. Every other field agrees, `z`, `pitch` and `last_pitch`
among them:

| record | unit | `z` | `last_z` ours | `last_z` theirs | `pitch` / `last_pitch` |
|---|---|---|---|---|---|
| 55 | `2/55` (`ox` 233), unit slot 4089, at (38377, 19206) | 1857 | 1882 | 1857 | −20.0 / −22.0 |
| 215 | `2/215` (`ox` 240), unit slot 4124, at (39108, 17665) | 2285 | 2302 | 2285 | −14.0 / −12.0 |

**What the two are.** `--rec units:-1` over 9800 to 9804 shows the same `o` and `ox` as `TypeIndex` 295 (domain 2)
through 9802 and as 301 (`advanced_fighter`, domain 2) from 9803. So who 2's two planes are **upgraded in place**
on 9803, not born. Both sides show the re-init's marks on 9803: `avg_speed` and `last_speed` 0, `stopped` 1,
`cur_anim` 0. On 9802 they stood at `z` 1882 and 2302. On the tick from 9802 each figure stepped down first,
25 and 17 (`pitch_plane`: `last_z = z; z += pitch · 25 / 20`, −20.0 and −14.0). The gain was then applied to the figure that had already
moved.

**Which side acted: theirs.** It made a write that ours lacked. `Unit::set_type@00612fa0`'s `SET_TYPE_NORMAL` tail
(decompile `:300`–`:311`) calls `Guy::set_new_location(guy i, unit x, unit y, 1)` for each squad figure.
`Guy::set_new_location@005d86f0` sets `z` (`+0x14`) only for these types:

- a land type: the ground;
- domain 1: 0;
- domain 2: only under `+0x2b4 & 0x20`, the helicopter's climb (`:40`–`:54`).

Then `param_3 != 0` copies `x`, `y` and `z` into `last_x`, `last_y` and `last_z` (`+0x68`, `+0x6c`, `+0x70`,
`:66`–`:70`). A plane's figure therefore ends the upgrade tick with `last_z == z`. Ours'
`SimSetType::seat_guy` (`crates/sim/src/units/set_type_adapter.rs`) wrote the point into `last` and cleared the land
heights (`Guy::seat_heights`). A plane's figure-0 height lives in `Unit::airframe`, so ours never reached it.

**Built.** `seat_guy(0)` on a domain-2 type now runs the helicopter's climb (`Sim::helicopter_climb`, which answers
nothing for a fixed-wing type) and then copies `airframe.last_z = airframe.z`. **Test**:
`a_re_typed_aircraft_s_figure_copies_its_height_into_last_z` (sim, `air/airbase/tests.rs`). A Fighter at `z` 1857
and `last_z` 1882 re-typed reads (1857, 1857). A helicopter re-typed climbs 30 once and copies. **Mutations**
(`tools/mutate.py`):

- the copy dropped: `mutation: held — zsh exited 101`, the plane's assert red at (1857, 1882);
- the climb dropped: held, the helicopter's assert red at (158, 158).

**Score**: `the_twenty_fourth_held_out_games_score_as_pinned_rows_133_and_153`. Row 133's units and guys go
20,235 → 20,236 agreeing, and its first parting goes 9803 → 12523 (world). `print_ranges … 9800 12748` reads 33
ranges, all on the world line from 12523 (`seen`, `seen3`, `wcoord_seen`).

**How confident.** The value diff and the listing say the same thing. The copy is `param_3`'s, the same write
§40.2 already built for `last_x`/`last_y`. The helicopter's half is the listing's, and no capture re-types a
helicopter.

**What is not established.**
- The helicopter's climb at a re-type has no diff: no capture on disk re-types a helicopter.
- The crew figures past the squad on an air type: `Guy::set_new_location`'s crew loop seats them with their own
  `param_3`. No air type here carries a crew whose height the guys line reads apart from guy 0's.

**The next word, 12523: world.** Its `seen`, `seen3` and `wcoord_seen` bytes part: ours sets fog bits (`0x05`
against `0x04`, `0x0a` against `0x08`/`0x02`, `0x4a` against `0x0a`) where theirs holds them clear. That is a
vision parting, and run2433's ranges cover it (sets to 12748).

## 113. Parity held out, twenty-third: row 103 from 15424, a Space Program's close resyncs the fog (item 5234)

East Indies, run2410, `item5212-row103-24000.rcx`, scored on run2443's ranges (§107). **The build moves row 103 and
row 133 of the twenty-fourth (§101) together**: on each row's word a captured Space Program closes, and theirs resyncs
the fog at that close.

**The word, 15424, read whole.** §111's table printed 32 entries of each fog range. Over the whole plane the base
parts on 1,124 `seen` bytes, 624 `seen3` and 269 `wcoord_seen`, and every player's bit is in them (`0x01` to `0x80`),
not 6's and 7's alone. Most are bits ours holds and theirs has dropped. 15423 agrees. So theirs forgot the current
plane on 15424 and relit it: a resync, on a frame that is not `frame % 100 == 0x21`.

**The writer.** `GameDaemon::update_all_seen@00732840` has three callers: `process_all`'s hundredth frame, the game's
start in `Game::run`, and `Build::close@00628980:376`–`:395`. The close's arm sits in the wonder-type arm, past the
slot's (`:369`). It is gated on the building being active: the `flags & 4` local written at `0x6289e5` and tested at
`0x628fce`, whose zero arm is `remove_unbuilt_wonder`. When the building is `is(0x21e, 0)` (`SPACEPROGRAM`), and its
owner lacks `has_preq(REVEAL_ENEMY_BONUS)` and `LeaderData +0x59e4` (`num_units[0x141]`, a Fouché) is 0, the arm
clears the owner's `leader_flags & 0x800` and calls `update_all_seen`. `Wall::close` has already run, so the closing
building lights nothing.

**Both sides' records.** Row 103: builds `7/2003`, TI 542 (Space Program, a building), at (51264, 8448), who 7's on
15423, and `6/2067`, TI 542, at the same place, who 6's on 15424 (`print_ranges … --rec builds:-1`, both sides equal).
It is a member of the city who 6 captures (§107). `capture_city` activates the copy and closes the old building after
the plunder, so the resync runs after `6/2067`'s activation. Row 133 (run2430's file, run2433's ranges): `6/2029`,
TI 542, at (22848, 42240), who 6's on 12522, and `1/2114` there, who 1's, on 12523.

**The build** (`crate::cities::city`, `close_building_for`). The arm sits between the border wonder's fix and
`forbidden_city_close`, the order of theirs' `0x21e` and `0x213` arms. Ours derives `0x800`
([`Sim::sees_every_unit`]), so the arm calls `update_all_seen` alone. The gate reads `active`, the Space Program's
line (`is_space_program`, by `wonder_line`), `holds_bonus(who, reveal_enemy_preq)` and `fouche_stands(who)`, which
is split out of `sees_every_unit`. Killer: `a_space_program_s_close_resyncs_the_fog` (`crate::vision` tests). A stale
bit far from every disc is forgotten when an active Space Program closes. It stays when a Pyramids closes, or when a
Fouché of the owner stands. `tools/mutate.py --edit` dropping the call: exit 101, the test fails on its first
assertion. Held.

**The value diff.** `print_ranges … run2443/map-18 15423 15430 --all` on the built tree: 0 ranges, against 3 on the
base (on 15424, `seen` byte 1009 ours `0x40` theirs `0xc0`, byte 1003 ours `0x40` theirs `0x00`; `seen3` 1368
ours `0x40` theirs `0x00`; `wcoord_seen` 231 ours `0x40` theirs `0x00`, among 2,017 parted bytes). Row 133:
`print_ranges … run2433/map-7 12519 12523 --all`: 0 ranges, where the base parted on 12523's fog planes.

**The score.** Row 103 (`the_twenty_third_held_out_games_score_as_pinned_rows_83_and_103`, re-pinned with
`repin_held.py --row 103`): world 15424 → 15901 (agreeing 15891 → 15901; ours 818273392, theirs 4280802852 there).
The row's first parting moves 15424 → 15898, on units, ammo, guys and leaders, the lines §111 left there. Row 133
(`the_twenty_fourth_held_out_games_score_as_pinned_rows_133_and_153`, `--row 133`): world 12523 → whole (agreeing
20225 → 20236). Measured on the tree merged with item 5233 (§112: units and guys whole), the row holds eleven whole
lines and parts first on leaders alone, on 16772. Neither row becomes whole, so no held-out line moves.

**What is not established.** The arm's two refusals, `REVEAL_ENEMY_BONUS` and a standing Fouché, are read and
killed in the test, but no capture holds a Space Program closing under either. A Space Program closed in any other
way (razed, or deleted) takes the same arm, and no capture has shown one. `docs/VISION.md` §6 is amended in place.

## 114. Parity held out, twenty-fourth: row 53 from 9814, a push's kill leaves the army's count (item 5235)

East Indies, the second age's start, run2426 (24,001 states), `item5218-row053-24000.rcx`, read on run2434's ranges
(§109). **Score: row 53, every line 9814 → 21605 or past**: units 9815 → 21605, groups 9814 → 21620, guys and world
9815 → 21607, ammo 9816 → 21616, leaders 9816 → 21626, builds 9829 → 21628, cities 9846 → 21711, deaths 9824 → 21884,
goods 9927 → 22852, and items whole (11254 → none). No line was whole before that is not now, and the row is still
parted, so the held-out line stays 6 of 8.

**The leaf.** `print_ranges … run2434/map-18 9810 9815`: one range on 9814. Group record 414 (who 6, pool slot 30)
reads `army` 11 ours and 9 theirs. Every other field and the list agree: one member, `6/43` (Catapult, `TypeIndex`
265, land), stamped 9813. So both sides put `6/43` into an army on the tick from 9813, and they chose different ones.

**Which side acted, and on what.** Ours' army print (`RON_DEBUG_ARMIES=9810-9815` through
`a_recording_s_line_solved_on_a_frame`) shows all sixteen of who=6's slots valid on 9813. Armies 1, 2, 4, 5, 6, 9 and
11 each count one unit. `Armies::init_army@006f36a0` takes the fewest `num_units` (`ArmyData +0x10`), ties to the
later slot, so ours took 11. Theirs took 9, which it can do only if army 11 counted more than one. Army 11 counted
four on 9812 in ours: the Phalanxes `6/158`, `6/197`, `6/224` (`TypeIndex` 133, land) and the Light Horse `6/211`.
On the tick from 9812 the three Phalanxes leave army 11's record 419 for record 392, a non-army group with a move
(`army` −1, `num` 3, `stamp` 9812). The dump agrees on both records on 9813, so both sides made the same push.
`6/158` is hit on that tick (`dframe` 9812).

**The term.** `Groups::push_group@0070f9e0`'s second walk takes each member out of the group its `+0x80` names
through `Group::kill@00714110` (`docs/ARMY.md` §3.4). Neither function calls into `Army`. `kill` shifts the list,
stamps the record and runs the speed tail. Nothing writes `ArmyData`'s `role` or its four counts until the army's
next `Army::normalize@006f9b50`. Ours followed the kill with its own recount (`Sim::army_recount_after_kill`, item
350), which already kept the group record's `role` (item 4551) and the list (item 5026). It still rewrote the counts,
so army 11 read one. `docs/GROUPS.md` §3.4 had named the counts as not established.

**The build.** `army_recount_after_kill` (`crate::groups::group::pool`) now keeps the army's `role` and its four
counts (`num_units`, `num_captains`, `num_standard`, `num_decoys`) as well. With it, `print_ranges … 9810 12000`
prints no range, and the score test reads row 53 as above.

**The killer.** `a_push_s_kill_leaves_the_army_s_count_for_init_army` (`crate::ai::army::tests`) fills the sixteen
slots with one unit each and gives the last a second unit. A push takes that unit out. The army must still count two,
and `init_army` must take the slot before. Under `tools/mutate.py`, restoring the recount's counts failed it:
`mutation: held — zsh exited 101`, the killer the only red of `ai::army::`'s 73.

**What is not established.** The counts' other readers between a kill and the army's next normalize. The AI's
attack and retreat tests read `num_units` and `num_standard`, and `ArmyData::get_unit` walks `num_units` against a
list that is now shorter. No capture has parted on one, and none is compared by a dump, because no capture writes an
`ARMYDATA` record. **The next parting**: units on 21605, with ammo 21616 and guys and world 21607 after it. Whether
run2434's ranges reach it is in item 5235's journal.

## 115. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 116. Parity held out, twenty-fourth: row 53 from 21605, a human's unit takes no think tail with the cheat off (item 5237)

East Indies, the second age's start, run2426 (24,001 states), `item5218-row053-24000.rcx`, read on run2444's ranges
(`RNG_FROM=21601`, to 24,000). **Score: row 53 whole**, every line 24,001 of 24,001: units 21605, guys and world
21607, ammo 21616, groups 21620, leaders 21626, builds 21628, cities 21711, deaths 21884 and goods 22852, each →
none; walls and items were whole already. The twenty-fourth reads 7 of 8 on the tree after it.

**The leaf.** `print_ranges … run2444/map-18 21601 21606`: units record 92 parts on 21605. It is who 0's Transport
Barge `0/92` (`TypeIndex` 320, sea), empty, standing at (20243, 66060) since 20891. Ours holds a `MOVE_TO` (21912,
46488): `orders.count` 1, `dest_angle` 52953088, `orders_x`/`orders_y` 21912/46488. Theirs holds no order:
`dest_angle` −628359168, `orders_x`/`orders_y` 20243/66060. Every other field agrees, and on 21606 the path and
`idle` (0 ours, 53 theirs) follow.

**Which side acted.** Ours did; ours' watch (`RON_DEBUG_UNIT=0/92`) shows the order appear on 21605 with no package
for the barge. Who 0 is the battery's human. Its file carries the `toggled` kind twice, a `CheatAiToggle` on 10202
and again on 21602, so `ai_off` reads true from 10202 and false again from the tick that consumes 21602's package.
The barge's `(o + frame) & 31` phase is 0 on 21604 (92 + 21604 = 21696). So 21604 is the first think after the cheat
cleared, and ours' tail moved it (which arm of the tail was not read; the barge is a `CARRY` type, so
`think_carry` is the likely one).

**The term.** `Unit::think@005f6e40` at `LAB_005f730d` reads `uVar4 = leader_flags & 4`. It enters the block when
`uVar4 != 0 || ai_off != 0`, and runs the arms that `uVar4 != 0` guards: the human's auto-explore (`think_scout`) and
the spellcaster turn. Then `if ((unit_masks & 0x40000) == 0) goto LAB_005f761a`, the function's return.
`leader_flags & 4` is the human's word (`Nation::human`; `docs/INPUT.md` §11.4 measured it set on who 0, the human),
and `0x40000` is set only for a leader that is not a plain human. So a human's unit never reaches the tail
(`think_fish`, `think_merchant`, `think_carry`, `think_scout`, the army join), whatever `ai_off` reads. Ours read the
block as `ai_off && !ai_driven(owner)`, which took `leader_flags & 4` for the computer's word. A human's unit got the
tail whenever the cheat was off, and no capture before this one gave a human a unit the tail moves.

**The build.** `Sim::work`'s gate (`crate::orders::think`) is now `(human || ai_off) && !unit_ai_bit(owner)`, both of
the original's terms. Under it, `print_ranges … 21601 24000` prints `0 ranges differ`, and the score test prints row
53 `agreed [24001; 12]`, `first []`. `repin_held.py --row 53 --write` re-pinned it.

**The killer.** `a_human_s_boat_takes_no_tail_with_the_cheat_off` (`crate::units::think::fish::tests`). An unpacked
fishing boat on its 1,024-frame look, with fish five cells off, walks to the fish for a computer and stands for a
human, with the cheat on and with it off. Under `tools/mutate.py`, the old one-term predicate failed it at the
human-with-the-cheat-off assert (`mutation: held — zsh exited 101`), the only red of the 80 `think` tests.

**What is not established.** A human leader with the auto-manage option (`leader_flags & 0xc == 0xc`) has units
carrying `0x40000`, and they take the tail. No lobby this crate mints seats one, so `unit_ai_bit` answers false for
every human's unit (the `SEAM` at the gate).

## 117. Parity held out, twenty-third: row 103 from 15898, a conquered player's planes die and its later units keep the AI bit (item 5238, the first act)

East Indies, run2410, `item5212-row103-24000.rcx`, read off run2443's ranges (§107). **No build: the first act
ended at the context cap (DECISIONS 134 §9).** It names two leaves on one tick, both read at the address with both
sides' values, and the build is the next item's.

**The word, 15898.** `print_ranges … run2443/map-18 15894 15898`: 15894 to 15897 agree, and 39 ranges part on
15898. On tick 15897 who 4 captures who 5's last city: every who 5 building leaves and 33 come up as who 4's
(`--rec builds:-1` over 15897 and 15898, both sides equal). Theirs' trace dates it: `Cities::capture_city`,
`Leader::lost_a_city`, `Player::lose` and `process_victory` are the frame's first draws (`report.py … draws 15897`,
138 draws). Who 5 is defeated, type 0, by the capture.

| record | field | ours | theirs |
|---|---|---|---|
| units, who 5 `o` 69 (Fighter, TI 289, air; uid 319, `myhits` 138, `damage` 80, orders STRAFE then AIR_PATROL on 15897) | the record | stands, `z` 1656 | gone, no deaths record |
| units, who 4 `o` 148 (TI 109, the Fighter's cell neighbour) | `down`, `down_who` | 69, 5 | −1, 0 |
| units, who 5 `o` 7 (Transport Freighter, TI 322, carrying `5/11`; born on tick 15897) | `unit_masks` | `0x0` | `0x40000` |
| leaders, who 5 | `move_orders_issued` (`+0x934`), `column_orders_issued` (`+0x938`) | 0x48, 0x52 | 0x47, 0x51 |
| the same | `combat_units` (`+0xa04`), `num_units[235]` (`+0x5938`) | 1, 1 | 0, 0 |
| guys | who 5's figure 69 and the records after it | the Fighter's figure | shifted by one |
| ammo record 6 (owner 4 `o` 98 at who 2 `ox` 32, launched on tick 15897) | `land_x`, `land_y` | 3916, 42505 | 3911, 42508 |

**Leaf one: a conquered player's planes die.** `Leader::defeat@006ecb00:104`–`:125` (the listing `6ecc30`–`6eccad`)
walks `o` from 0 to `unit_mark[who]`. A record whose `+0x8 & 1` is set asks vslot `+0xc0`, `UnitData::is_plane`. A
plane takes vslot `+0x158`, `Unit::die@0060eda0` → `Object::die(0, −1, 0)`: `dtype` 0, no draw and no deaths
record. Any other unit takes `Unit::clear_orders`. Every visited unit then loses `unit_masks & 0x40000`
(`6ecc9b`). The walk reads `objects.lists[who][o]` (`objects` at `0xc0ab70`) for the gate and
`units.lists[who][o]` (`units` at `0xc0aeb0`, the PDB's `S_GDATA32`) for the unit. `Units::make_valid@0061a960`
sizes the second list by `o`, so both name the same unit. Ours: `Sim::resign` already carries this walk
(`leaders/resign.rs`: `is_plane` → `die_quietly`), but `Sim::defeat` (`cities/city.rs`), the captor's path, clears
every unit's orders and kills no plane. So `5/69` flies on in ours.

**Leaf two: the AI bit is `init`'s, not the leader's.** `unit_masks & 0x40000` has three setters in the executable:
`Unit::init@00612100` (`612dc1`, when `leader_flags & 0xc` is not 4), `Unit::set_ai_control` (`605209`), and the
console. Its clears are `set_ai_control` and the defeat walk above. `Unit::swap_team@006118d0` keeps the new record's
own bit (`611a19`) and copies the rest from the old record (`611a31`). Nothing clears the bit on a unit born after
its leader's defeat. Who 5's `5/7` is born on tick 15897, after the capture's defeat: who 5's `5/11` boards a
Transport Freighter, and `5/7` was absent on 15897. Theirs prints it with `0x40000`. Ours derives the bit as
`ai_driven && !defeated` (`Sim::unit_ai_bit`, `units/think/scout.rs`), so it reads 0 there.

**The rest follows from these two, unproven.** `4/148`'s `down` is the Fighter in the same cell. The leader's
`combat_units` and `num_units[235]` count the Fighter. Ammo record 6 is aimed with theirs' draws 113 and 114 on the
tick, and its landing parts by a few units. Ours' draws on the tick were not counted (no probe ran). The hypothesis is
that the surviving Fighter's flight draws ahead of the aim in ours. The two order counters and the guys' `cur_anim`
and `end_time` on `1/37` and `5/60` are not traced to either leaf.

**The build owed.** Share `resign`'s unit walk with `defeat` (live units only: plane → `die_quietly`, else
`clear_orders`). Store the AI bit on the unit: set at birth off `ai_driven(owner)`, cleared by the defeat walk on the
units it visits, and taken from the new owner at a swap. Then `unit_ai_bit` reads the unit, and its 24 sites move
with it. A killer for each: a captured last city kills an airborne plane of the loser's, and a unit the loser makes
after the capture keeps the bit.

**What is not established.** Ours' draw count on tick 15897. Whether `+0x8 & 1` leaves out a garrisoned or carried
unit from the walk (here every who 5 unit but the newborn agrees, so none was missed). ~~`Unit::set_type`'s call into
`init` would set the bit again on an upgrade after a defeat, and no capture shows one.~~ `set_type` does not call
`init` (§121.2). ~~Ours' `resign` derives the bit too, so a resign's later births carry the same gap.~~ Both
defeats share the walk and the unit holds the clear (§121.1, §121.2).

## 118. Parity held out, twenty-fourth: row 133 from 16772, a locked-teams capital pays its plunder per defeated seat (item 5239)

**Row 133 is whole: leaders 16772 → 20,236 of 20,236, and every one of the twelve lines agrees to the original's
close.** Its whole lines go 11 → 12. Re-pinned with `repin_held.py --row 133 --write`. Read off run2445, §118's own
take (`RNG_FROM=16768`, every line to the original's close on 20235; `docs/RUNS.md`).

**The value diff, 16772** (`print_ranges … item5218-row133-24000.rcx run2445/map-7 16768 16773 --all`, then
`--rec leaders:5` over 16771 and 16772): 16769 to 16771 agree on every line. On 16772 leaders record 5 parts on five
of its 62 `LeaderDataEncrypt` words, `bucket[g]` for Food, Timber, Wealth, Metal and Oil (goods 0, 1, 2, 4, 5), and
on nothing else:

| good | 16771, both | 16772 ours | 16772 theirs |
|---|---|---|---|
| Food | 12749 | 13401 | 13251 |
| Timber | 16304 | 16956 | 16806 |
| Wealth | 13252 | 13904 | 13754 |
| Knowledge | 2449 | 2449 | 2449 |
| Metal | 10693 | 11344 | 11194 |
| Oil | 25623 | 26275 | 26125 |

Every `leftover`, `income` and `rate` agrees. A gain the same size in every good but Knowledge is no income. It is
`capture_city`'s first-capital plunder, which pays exactly those goods (§8.3 of `docs/CITIES.md`). Ours paid 650, and
theirs 500.

**What the trace says happened.** The take's coverage (`report.py … coverage 16770 16771 16772`) has
`Leader::lost_capital` entered for the first time in the game on 16771 and `Game::retake_capital` on 16772. Who 5
took a capital on the tick from 16771. The loser's `lost_capital_*` leaves, the cities line and the builds line agree
on both sides, so the captured city, its level and its members are one city on both sides. The difference is in how
the base was turned into a payment.

**Which side acted: both, on different arms.** `capture_city@00733380:653`–`:654` sends a capital whose loser is not
yet marked `0x400000` to the first-capital arm, unless `local_88` (the Persians) or `team_style == 3`. That arm
(`:833`–`:880`) marks the loser and then branches on the game's team style:

- styles 1, 2 and 9: `local_28 = CAPITAL_PLUNDER_ASSASSIN × max(1, n)`, where `n` counts the eight slots whose
  `leader_flags & 3 == 1` (a seated slot with the live bit cleared, which only `Leader::defeat` does);
- every other style: `local_28 = max(local_28, CAPITAL_PLUNDER)`.

`Constants::init@00569a90` loads `capital_plunder_assassin` from `CAPITAL_PLUNDER`'s own key (`+0x9b14`, read twice),
so both are 500. The take's `gamelog_p.txt` reads `TEAM_STYLE 1`. Ours had only the floor:
`max(650, 500) = 650` against theirs' `500 × 1`. The base of 650 is the head's (`capture_view`: 100 per level above
one plus 25 per swapped member), and it agrees with the original's, because the cities line does.

`docs/CITIES.md` §12 had the arm as `max(1, live nations)`. The walk subtracts each `& 3 == 1` slot from
`num_nations` and then takes `num_nations` less that, so the count is the defeated seats. A count of live nations
here would have paid 3,500.

**Built.** `Sim::plunder_on_capture` (`crates/sim/src/cities/capture.rs`): the first-capital arm needs
`team_style != 3`, and on styles 1, 2 and 9 its base is `capital_plunder × max(1, Sim::defeated_seats())`.
**Test**: `a_locked_teams_capital_pays_its_plunder_per_defeated_seat` (sim, `cities_tests.rs`). **Mutations**
(`tools/mutate.py`), each `held — zsh exited 101`:

- styles 1, 2 and 9 never matched: red at (650, 500), "nobody defeated";
- the count replaced by 1: red at (500, 1000), "two defeated";
- the floor of one dropped: red at (0, 500);
- the style-3 gate dropped: red at the loser's mark, (650, true) against (650, false).

**The value diff on the built tree**: `print_ranges … run2445/map-7 16768 16800`, 0 ranges. The score test,
`the_twenty_fourth_held_out_games_score_as_pinned_rows_133_and_153`, prints `agreed [20236; 12] first []`.

**How confident.** For style 1 with none or one seat defeated, the value diff and the listing say the same thing. The
listing alone gives the count's sign and the floor of one. Style 3 rests on the reading.

**What is not established.**
- A style-1 capital taken with two or more seats defeated: no capture on disk.
- Team style 3's plain arm for a capital: no capture on disk.
- The Persians' `local_88` conjunct, still not built (`docs/CITIES.md` §12).

**The next word**: none on row 133. The row is whole to the original's close.

## 119. Parity held out, twenty-fifth: row 28 from 5402, a builder whose site died is handed a gather on it (item 5240)

East Indies, the seventh age's start, run2436 (24,001 states), `item5230-row028-24000.rcx`, scored on run2446's
ranges (5398 to 11626, the tracer's cap). The twenty-fifth's first leaf: it joins `SPENT` here.

**The word, 5402, read whole.** `print_ranges … run2446/map-18 5398 5402`: 5399 to 5401 agree, and on 5402 eight
ranges part, all on one record: who 0's Citizen `0/4` (uid 11, TI 50, land, human-owned). On 5401 both sides hold
one order, `BUILD_AT` (6) on `0/2012` (uid 37), flags 4, and `unit_masks` `0x40c`. On 5402 theirs holds `GATHER` (7)
on the same `0/2012`, flags 0, its body tile (−1, −1), type 421, wait 0, `goto_build` 1, `non_flat` 0, `dist_mod` 0,
and `unit_masks` `0xc`. Ours holds no order and keeps `0x40c`. The solve's sums (§110: `da 2475`, 933 records
changed, no fit) were the walk's, not this frame's parting.

**The direction.** `0/2012` is an Oil Well (TI 421), unbuilt (`job_counter` 16025 of 42000), damaged 281 of 800,
at (23424, 59520) on 5400. It is gone from the builds line on 5401 on both sides: who 0's buildings 13 → 12, uid 37
printed nowhere. So the site died on 5401 alike, and on 5402 the builder's `Unit::do_build@005eebf0` takes its
dead-site arm on both sides: the object's vslot `+0xc` answers 0, `kill_current_order`, and, with no order behind
it, `build_done(ox, who, unit_gather_respond_range · 0xc0)`. Theirs acted in that call, and ours did not.

**The leaf.** `Unit::build_done@00603bf0`'s tail (`00603d14` on, past the human's build, gather and repair
searches, none of which a stance-0 Citizen's empty search took) asks `ox >= 0` and that the order's player is the
unit's. It then reads the object in `objects[who][ox]` by its data alone: vslot `+0xac`'s type `+0x90` (a
gatherer), `+0x144(0x1a4, 1)` and `+0x144(0x1a6, 1)` (not a University or an Oil Platform), and
`BuildData::num_gatherers` under `gather_max` (`+0x80`). That gives `add_gather_order(ox, QUEUE_NEW, 0)`. **No
test of the object's life is on the path.** `add_gather_order@0061a5c0` reads the dead slot as well: its uid (`+0x30`)
and type (`+0x18 → +4`) into the order, and its type's `+0x94` (flat) for `dist_mod`. Its `61a5f7` takes `0x400` off.
Ours' tail (`Sim::build_done`, `crate::orders::jobs`) asked `bd.alive && bd.owner == who`; the `alive` was ours alone.

**The build.** `bd.alive` is struck from the tail; `bd.owner == who` stands for the order's player test, since a
dead building keeps its owner. Killer: `a_builder_whose_site_died_is_handed_a_gather_on_it`
(`crate::orders::all_gathering_tests`). A stance-3 human builder, whose only arm is the tail, is handed `GATHER` with
`goto_build` on a dead gather-type site, and loses `was_builder`; another player's slot lays nothing.
`tools/mutate.py --edit` putting `bd.alive` back: exit 101, the test red on its first assertion. Held.

**The value diff.** `print_ranges … run2446/map-18 5398 12000` on the built tree: **0 ranges differ on
5398..=11626**, where the base parted on 5402 (`unit_masks` ours 1036 theirs 12, `orders.count` ours 0 theirs 1,
and theirs' order's five ranges alone).

**The score** (`the_twenty_fifth_held_out_games_score_as_pinned_rows_8_and_28`, re-pinned with `repin_held.py
--row 28`): row 28's units 5402, guys 5403, world 5410, ammo and deaths 5427, leaders 5431, builds 5436, cities
5437, goods 5509 and items 6206 all go whole to 24,001. Groups 5404 → 11890 (agreeing 5427 → 13481; ours
3139386640, theirs 4291378364 there). Eleven of twelve lines whole; the row's first parting is groups on 11890,
past run2446's ranges, so its next leaf needs a ranges take from 11886.

**What is not established.** The dead slot is read as the building record ours keeps; the original's slot after a
death is the dead object until `objects` reuses it, and no capture shows a builder's site reused within the frames
between its death and the builder's next think. What the gather on a corpse does on the frames after is diffed only
as far as run2446's ranges reach (11626), where both sides agree.

## 120. Parity held out, twenty-sixth: residue 18 on the Huge map with eight seats, declared, taken and pinned as found (item 5241)

**The rule** (DECISIONS 179 §4, 182 §3, 184 §6): the row rule's next at the Huge size, residue 18's eight rows, the
eighth battery's (rows 18, 38, …, 158: three Great Lakes, two Great Sahara, two East Indies and one Australian Outback
by `MAP_STYLE`), again on `MAP_SIZE` 5 with §73's recipe: eight seats, the lobby's own and item 5100's Huge additions,
four teams of two by place (0, 1, 0, 1, 2, 3, 2, 3), to 24,000 with the fifteenth's human. The eighth battery played
these lobbies on the small map with three seats; the original had not played any of them at the Huge size with eight.
Residue 18 has no ninth while `Start:` counts no row 178.

**The declaration is item 5241's first commit** (`ec7329762`, pushed and named to the driver before any file; no word
changed the booked shape): `held_twenty_sixth.rs`, the twenty-fifth's declared file copied, so its line is
`held_out::line_of` (DECISIONS 184 §4); `TWENTY_SIXTH_EIGHTS` (the eighteenth's), `HELD_OUT_TWENTY_SIXTH` and
`TWENTY_SIXTH_HUMANS`, printed by `RON_HELD_OUT_PRINT=26` and held by
`the_twenty_sixth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats` (seen red under `tools/mutate.py` with the teams
`0, 1, 0, 1, 2, 2, 3, 3`: `mutation: held — zsh exited 101`, `row 18: the lobby the rule named, seated`). Every row's
lobby holds two seats of its own and takes all six additions; every row builds at 90 by 90 (no New World) and gives the
rule a human; none refuses. The lobbies' own computers are tribes 11, 16, 3, 17, 7, 11, 8 and 18; one row seats a tribe
twice: row 98 two Egyptians (Ramesses II, the lobby's, and Cleopatra, the sixth addition). The battery `TWENTY_SIXTH` is
`run2447 + k`, on `BATTERIES`, off `SPENT`, with its seam walk and an empty `FALLBACK` row;
`a_battery_s_rows_are_the_row_rule_s` holds it to residue 18 at the Huge size, and the Huge map's next is residue 6.
`repin_held.py` finds its rows by run (`REPLAYED`, 2447 to 2454), and `NEWEST` is the twenty-sixth's table. `ORDINALS`
names the twenty-seventh.

**As found, 7 of 8 whole** (`TWENTY_SIXTH_LINE` (0, 0) → (7, 8); runs 2447 to 2454, `docs/RUNS.md`; scored on the
trunk of the hour, `f962d84b6`). Each row's first parting, ours then theirs:

| row | map, start age | run | states | whole | first parting |
|---|---|---|---|---|---|
| 18 | Australian Outback, 0 | 2447 | 24,001 | 12 | none |
| 38 | East Indies, 0 | 2448 | 9,173 (closed on 9172) | 12 | none |
| 58 | Great Sahara, 2 | 2449 | 13,503 (closed on 13502) | 12 | none |
| 78 | Great Lakes, 4 | 2450 | 6,830 (closed on 6829) | 12 | none |
| 98 | Great Lakes, 6 | 2451 | 10,976 (closed on 10975) | 1 (walls) | units 9155 (2096928038, 292853469); ammo, deaths, guys, leaders and world 9155, builds 9158 |
| 118 | East Indies, 0 | 2452 | 24,001 | 12 | none |
| 138 | Great Lakes, 0 | 2453 | 7,957 (closed on 7956) | 12 | none |
| 158 | Great Sahara, 0 | 2454 | 20,103 (closed on 20102) | 12 | none |

- **Seven rows whole as found**: two to 24,000 (rows 18 and 118) and five to the original's close (38, 58, 78, 138,
  158). Lines 85 of 96; reach 98 % of states, 100 % of the first 6,001. The Huge map's nine batteries read 1, 1, 4, 4, 6, 4, 6, 7 and 7 of 8 as found, the
  eighteenth to the twenty-sixth.
- **Row 98 parts alone**, six lines on one state, 9155 (units, ammo, deaths, guys, leaders and world), in a Great Lakes
  game from the seventh age (`STARTING_TECHNOLOGY` 6), as the twenty-fifth's row 28 did in an East Indies game from
  the same age. Builds part on 9158, cities 9170, groups 9174, items 9821 and goods 10041; walls agree to the close.
  The solve (`tools/adler_solve.py` on 9155, item 5241's journal): `da 439 db 37993`, no one-byte fit, 517 two-byte
  fits; against the state before, three units records are new, one gone and 1,394 change.
- **The game's end** (`GAME_END` (97, 99) → (102, 105); `ENDS` with run2448 to run2451, run2453 and run2454): rows 38,
  58, 78, 138 and 158 end on the original's tick, the human defeated (`defeated` 0x01, defeat type 0) on each. Row 98
  is not over in ours by the original's close on 10975: it parted on 9155, and no slot is won or defeated in ours.
- **The strata** (`AS_FOUND_BY_START_AGE`): first-age (43, 66) → (48, 71), rows 18, 38, 118, 138 and 158 whole;
  later-age (29, 78) → (31, 81), rows 58 (age 2) and 78 (age 4) whole and 98 (age 6) parted.
- **The takes' length and size.** Run2447 to run2454 ran 18:50 to 21:10 −05:00 on 2026-12-13, one at a time, every
  one on lane 1 at its first launch with a 600 s stall limit, every one `success`. The two that ran to 24,000 took
  1,675 and 1,707 s; the six that closed early, 491 to 1,428 s. The disk read 90 GB free before the first launch, under
  the driver's 100 GB floor; the captures held until Ramon lowered it to 60 GB through the driver, and the chain read
  98 GB at the first launch and 90 GB at the last, each tree compressed in place after it was filed
  (`archive_compress.py`, one named tree).

**What is not established.** Why row 98 parts on 9155: no leaf is read before the last pin (DECISIONS 170 §4); the
solve names candidates, not the parting. The seam walk (`held_seams`) was not run over the takes, on 5126a's ground.

## 121. Parity held out, twenty-third: row 103 from 15898, the defeat's walk, built (item 5242)

East Indies, run2410, `item5212-row103-24000.rcx`, scored against run2443's ranges. §117 named the two leaves,
and this section builds both. **The first parting moves from 15898 to 15901**, where only the leaders line
parts; units, ammo and guys move from 15898 to 16937 and 16938. **Items, whole before, now parts on 20332**: a
regression by consequence, named below.

**121.1 The captor's defeat runs the resign's walk.** `Leader::defeat@006ecb00:104`–`:125` is one walk whatever
the defeat's type. A live plane (`UnitData::is_plane`, vslot `+0xc0`) dies through `+0x158`
(`Unit::die(0, −1, 0)`: no draw, no deaths record). Every other live unit takes `Unit::clear_orders`. Every
visited unit then loses `unit_masks & 0x40000` (`6ecc9b`). Ours carried that walk in `Sim::resign` alone.
`Sim::defeat`, the captor's path, cleared orders on every unit, dead ones included, and killed no plane. Both now
call `Sim::defeat_unit_walk` (`leaders/resign.rs`). On 15898 Fighter `5/69` (TI 289, air) is gone on both sides,
with no deaths record. Who 4's `4/148` reads `down` −1 and `down_who` 0 on both sides (ours was 69 and 5). Who 5's
`combat_units` and `num_units[235]` read 0 on both sides (ours was 1).

**121.2 The AI bit is the unit's.** `Unit::init@00612100:585`–`:586` sets `0x40000` when the owner's
`leader_flags & 0xc` is not 4. The defeat walk clears it on the units live at the defeat, and so does
`set_ai_control` when called with 0 (the setter of `605209`). No other code clears it. `Unit::set_type@00612fa0` does not
call `init` (its body calls only `Guy::init_real`), so an upgrade does not set the bit again. That settles §117's
open question. Ours now keeps the clear on the unit as `Unit::ai_bit_cleared`, written by the walk and carried
across a regrow by `copy_unit_masks` (the word is copied whole). `Sim::unit_ai_bit(u)` reads
`ai_driven(owner) && !ai_bit_cleared`. No state of this crate changes `ai_driven` in play, so reading it at the
read gives the same answer as reading it at the birth. Its 19 sites now pass the unit. On 15898 Transport
Freighter `5/7` (TI 322), born on 15897 after the defeat, prints `unit_masks` `0x40000` on both sides (ours was
`0x0`).

The value diff, on 15898: 39 ranges part before the build and none after. Over 15899 to 15901, 168 ranges part
with the build reverted (`tools/mutate.py --patch`, both arms) and one with it.

**121.3 The killers.** `a_captor_s_defeat_kills_the_loser_s_planes_and_spares_the_rest` and
`a_defeat_clears_the_live_units_bit_and_a_later_birth_keeps_it` (`units/think/scout/unit_bit_tests.rs`). Each
fails on its own mutation and on no other: the walk's plane arm turned off (line 72), and the bit derived off
the leader again (line 46).

**121.4 The next word, 15901: ~~the captor's `effective_pop`~~ — the captor's `min_other_team_terr` (`+0x9e8`); the byte
below counts from the range's `who`, `+0x8` (§127.1).** Leaders record 4, byte 2528 (`+0x9e0`,
`effective_pop`): ours `0x4b` (75), theirs `0xc9` (201). It was hidden behind 15898: with both builds reverted
the same byte parts on 15901. `production_ai@006c1960:17`–`:18` writes it as
`queued_units + control (+0x940) + 1`. `control` agrees, so the 126 is in `Leader::queued_units@006ce000`. That
function walks `objects[who][2000..]` for live, active buildings (vslots `+0xc` and `+0x4c`) and sums `+0x2f0` over
each queue entry whose type `type_avail(…, 1) > 3` answers yes. Who 4 took 33 of who 5's buildings on 15897. The
hypothesis is that a captured building's queue reaches theirs' count and not ours'; it is not read.

**121.5 The regression: items, whole, now parts on 20332.** Theirs prints an item range ours does not hold,
first call site `0x9377eb`. That is 4,400 ticks after the new first parting, with every line but walls already
parted by 18,869. ~~It is downstream of 121.4, not a mechanism of this build.~~ Not downstream of 15901's word:
§129.3 built it, and items still parts on 20332.

**What is not established.** ~~That the 126 comes from captured queues (121.4).~~ Answered by §127: the word is
`min_other_team_terr`, and a captured building's queue is cleaned (§127.4). The `+0x8 & 1` gate is read as
ours' `alive()`, and a carried or garrisoned unit's record is not separately checked (no unit of the capture's
parts on it). The bit's other setters, `set_ai_control` and the console, are not carried, and no capture reaches
either.

## 122. Parity held out, twenty-fifth: row 28 from 11890, an equal push onto an army's record is that record (item 5243)

East Indies, the seventh age's start, run2436 (24,001 states), `item5230-row028-24000.rcx`, scored on run2456's
ranges (11886 to 18906, the tracer's cap). No take: run2456 held the word.

**The word, 11890, read whole.** `print_ranges … run2456/map-18 11886 11890 --all`: 11886 to 11889 agree, and on
11890 one range parts: groups record 333 (who 5's pool slot 13), `stamp` ours 11889, theirs 11805. `--rec
groups:333` over the block: the record lists `[54]` on every frame on both sides, and on 11890 both sides moved it
alike, with `order_num` 1 → 2, `(ox, oy)` (59352, 29160) → (60504, 28104) and `o_angle` 307691520 → 562954240. So
both sides issued the group a move on the tick from 11889, and only ours restamped it. Its member is `5/54`, a
Flamethrower (TI 131, land, uid 578, 52 damage of 125), whose `orders_x/y` read (60504, 28104) on 11890 on both
sides.

**Who acted: ours.** A `#[track_caller]` probe on every stamp write (`RON_PROBE_5243`, committed and reverted whole)
printed one on 11889: `GroupState::copied`, from `push_group_slot` under `push_group`, from
`target_opportunity_in` under `do_damage_round`, `splash_strike` and `land`. That is `Unit::target_opportunity@005fffc0`'s
move-to arm (`:442`–`:451`): a stack group of the unit alone, `Groups::push_group(who, g, 1)`, and `action_move_to`
on the slot it answers. A second probe read the push's inputs. The list was `[3745]` (ours' index of `5/54`),
`last_group[5]` 13, slot 13's live members `[3745]`, so `pool_slot_for` answered 13. The slot's record, though, is
held by **army 10** (valid, `group.pool` 13), and no `Pushed` entry names it. On 11805 the Flamethrower was pushed
alone onto army 10's emptied slot (§9.5's army arm, item 4906), so the army's list is `[3745]` and the record's
`army` reads −1 (unlinked) on both sides.

**The leaf.** `Groups::push_group@0070f9e0` calls `Group::equals_group@00708000` against
`groups[last_group[who]]`, and when it answers yes it skips `get_open_slot` and `copy_group` (`copy_group` is the
stamp's writer, `006fa690:19`). `equals_group` compares `who`, `get_num` (each side normalized when its `id` is not
−1), `buildings` (`+0x49`) and the list, and never asks who holds the record. Ours' equal arm asked for a `Pushed`
entry on the slot with the same list. With none (the record is the army's), the army arm below it also refused
(`a.units.is_empty()` is false), and the push fell through to a new `Pushed` entry on slot 13, copied and stamped
11889. That makes two records on one index where the original keeps one.

**The build** (`Sim::push_group_slot`, `crate::groups::group::pool`). On the equal arm (`pool == last`), an army
whose group holds the slot with the push's own list is the record reused: `g.army` is that army, nothing is copied or
stamped. The `Pushed` arm's test is the same, by list. This is GROUPS' parked 4746a, and the twenty-fourth pass's
group 15 row 9. That pass built the arm in 2026-10 for any holder and it parted golden chapter 41 at 732, before items 4746 and
4906 made an army's slot one record. On this tree `chapter_forty_one_holds_to_the_golden_word` holds at its pinned
word 1770. Killer: `an_equal_push_onto_an_army_s_record_keeps_it_unstamped` (`crate::groups::group::tests`): an army's
emptied slot takes a lone unit's push on 11805, and the same unit is pushed again on 11889. Expected: one record on
the slot, `stamp` 11805, the army's seat. `tools/mutate.py --edit` striking the army lookup (`false && a.valid`):
exit 101, the test red with stamps `[11805, 11889]`, two records. Held.

**The value diff.** `print_ranges … run2456/map-18 11886 18906` on the built tree: **0 ranges differ on
11886..=18906**, where the base parted on 11890 (record 333 `stamp` ours 11889, theirs 11805).

**The score** (`the_twenty_fifth_held_out_games_score_as_pinned_rows_8_and_28`, 854 s, re-pinned with `repin_held.py --row 28`): row 28's groups, the one line not whole, go
from 11890 (agreeing 13481; ours 3139386640, theirs 4291378364) to whole. **All twelve lines are whole to 24,001**, and the
row has no first parting. The other seven rows are unchanged and green, so the twenty-fifth reads 8 of 8 by its pins.

**What is not established.** The arm takes an army whose own list is the push's. `equals_group`'s `buildings`
byte and the `get_num` after its normalize are read here only through `pool_members` (the live members). A push
equal by live members to an army's record whose raw list still holds a dead unit takes neither of ours' equal arms,
and no capture is shown to reach it. Golden chapter 41's October parting is not re-read. It holds here, and the
arm that parted it was the broader one.

## 123. Parity held out, twenty-sixth: row 98 from 9155, a bribed copy born past its hits is struck by a round theirs lands on it (item 5244, the first act)

Great Lakes, the seventh age's start, run2451, `item5241-row098-24000.rcx`, read off run2455's ranges. **No build:
the first act ended at the context cap (DECISIONS 134 §9).** It names the leaf at the address with both sides'
values, and the build is the next item's.

**The word, 9155.** `print_ranges … run2455/map-14 9152 9155` (exit 1): 9152 to 9154 agree, and 45 ranges part on
9155. On tick 9154 who 5's Spy `5/75` (TI 58) bribes who 2's Anti-Aircraft Battery `2/66` (TI 282, land; `myhits`
180, `damage` 174 on 9154, at (61848, 39144)). **Both sides take the bribe.** `2/66` leaves the units line on 9155 on
both sides, with no deaths record on either. On both sides `5/38`'s `up_who` turns from 2 to 5, so both threaded a
copy numbered 39 on that cell. `Unit::swap_team@006118d0` copies `damage` (`+0x24`, `:54`), and who 5's hits for the
type are 150 where who 2's are 180. So the copy `5/39` is born 24 past its hits. Ours' probe (`RON_PROBE_5244`,
committed and reverted whole) printed `swap 2/66 -> 5/39 old hp 6/180 … copy 5/39 hp -24/150 on_map true`.

| record | field | ours | theirs |
|---|---|---|---|
| deaths, theirs' record 25 | the record | none | `first_frame` 9154, `cur_anim` 18, (61848, 39144) `z` 35, who 5 `o` 39, piece 232, ammo −1, age 1, skeleton −1, guy 0 |
| deaths, every record after it | the records | ours' 25 on | shifted by one (96 ranges against 98) |
| units, who 5 `o` 38 (Infantry, TI 102, the copy's cell neighbour) | `up` (`up_who` 5 both) | 39 | −1 |
| ammo slot 10 (5/72's round at `2/66`; t2/3, flags 6 on 9154, equal) | the record | t3/3, `whom`/`ox` −1 | closed |
| ammo slot 17 (launched on tick 9154) | `land_x`, `land_y` | 3517, 39917 | 3460, 40008 |
| leaders, who 5 | eleven bytes, among them the words at `+0xa50`, `+0xa52`, `+0xa54`, `+0xa56` | one lower | one higher |

The guys' `end_time`/`cur_anim` on four units and one world cell byte also part.

**Who acted: theirs, with a kill ours never makes.** Theirs' trace (`report.py … run2455 rontrace.log draws 9154`,
201 draws) holds draw 170, `Unit::close+0xcb6 < Object::die+0x29 < Unit::die+0x19`, which reads 46395. That roll is
odd, which is `cur_anim` 18 for `dtype` 2, a round's kill (`combat::death_anim`). It follows draws 167 to 169,
`AmmoOut::dirt_splash` under `Ammo::inc_time+0x6dc`. `Ammo::inc_time@0067d380:259`–`:261` runs `graphic_finish` and
then `do_damage`. Slot 10 reaches its `total_time` on this tick, and it is the round that lands. Ours makes no draw
there, and ammo slot 17's landing parts by that one draw.

**The leaf: `check_hit` finds an open slot, whatever its hit points.** `Ammo::do_damage@00678060:76`–`:81` drops the
round's gone target (`2/66`, `+8 & 1` clear). `hit_target` then fails, and `check_hit@00678d90:38` calls
`ObjectsData::find_unit@0065ca80(landing, SEARCH_ALL, …, 0x180, …)`. Each object that walk visits is asked vslot `+8`
and vslot `+0xbc`. Off `vtables.txt`'s `Unit::vftable`, those are `SubObjectData::is_active` (`flags & 1`) and
`UnitData::is_on_map`. **The walk never reads hit points.** The copy is open: `swap_team` copies the old record's
`flags` byte but `0x40` (`:59`, `:63`), and `set_new_location` (`:77`) puts it on the map. So theirs' round on `2/66`
finds `5/39`, 28 by 24 from its landing (61876, 39168). `Object::do_damage` then kills it: a deaths record, the
`Unit::close` roll, who 5's leader counts and `5/38`'s `up` cleared. Ours'
`check_hit` (`combat/fight/projectiles.rs`) asks `u.alive() && u.on_map`, and `alive` is `health > 0`. The copy at
−24 is passed over, so the round flies on missed. The copy stays threaded, absent from the units line, with no
death. `Sim::slot_live`, `active` and `struck` (`combat/fight/stats.rs`) also read `alive()`. This crate carries no
`flags & 1` apart from hit points.

**The build owed.** Carry the slot's open bit apart from `health` for a swap's copy. A copy born at or past its hits
(`health ≤ 0`) while the old figure was active stays open, threaded and on the map. `check_hit`, `hit_target` and
`struck` find it, and a blow kills it through the ordinary kill arm, with its deaths record, roll and counts. Killer:
a bribed unit whose new owner's hits are under its damage is struck by a round landing on its point, and dies on
that tick with a `dtype` 2 deaths record. The twenty-sixth joins `SPENT` at that landing. **Built by item 5247 (§126)**, with one reader more than this
paragraph names: `Objects::inc_time`'s own `flags & 1` gate, where the copy's figure spends one `set_anim` draw
ahead of the round.

**What is not established.** What theirs does with such a copy when no round meets it: whether `Unit::process` or
anything else kills it, and whether the units line prints it with `damage` past `myhits`. The leaders words at
`+0xa50`..`+0xa56` and the other byte offsets are not named off `types.txt`. That they are the kill's counts is a
supposition, as are the guys' and the world cell's partings as the one draw's.

## 124. Parity held out, twenty-seventh: residue 6 on the Huge map with eight seats, declared, taken and pinned as found (item 5245)

**The rule** (DECISIONS 179 §4, 182 §3, 184 §6): the row rule's next at the Huge size, residue 6's eight rows, the
ninth battery's (rows 6, 26, …, 146: five East Indies, two Great Sahara and one Great Lakes by `MAP_STYLE`), again on
`MAP_SIZE` 5 with §73's recipe: eight seats, the lobby's own and item 5100's Huge additions, four teams of two by place
(0, 1, 0, 1, 2, 3, 2, 3), to 24,000 with the fifteenth's human. The ninth battery played these lobbies on the small
map with three seats; the original had not played any of them at the Huge size with eight. Residue 6 has no ninth
while `Start:` counts no row 166.

**The declaration is item 5245's first commit** (`ad4cdc152`, pushed and named to the driver before any file; no word
changed the booked shape): `held_twenty_seventh.rs`, the twenty-sixth's declared file copied, so its line is
`held_out::line_of` (DECISIONS 184 §4); `TWENTY_SEVENTH_EIGHTS` (the eighteenth's), `HELD_OUT_TWENTY_SEVENTH` and
`TWENTY_SEVENTH_HUMANS`, printed by `RON_HELD_OUT_PRINT=27` and held by
`the_twenty_seventh_rows_are_the_rule_s_on_the_huge_map_with_eight_seats` (seen red under `tools/mutate.py` with the
teams `0, 1, 0, 1, 2, 2, 3, 3`: `mutation: held — zsh exited 101`, `row 6: the lobby the rule named, seated`). Every
row's lobby holds two seats of its own and takes all six additions; every row builds at 90 by 90 (no New World) and
gives the rule a human; none refuses. The lobbies' own computers are tribes 2, 12, 1, 21, 7, 8, 10 and 1. Four rows
seat a tribe twice: row 26 two Germans (Alaric, the lobby's and the third addition's), row 66 two Indians (Queen
Chennamma, the lobby's, and Vikramaditya VI, the second addition), row 86 two Egyptians (Ramesses II and Cleopatra,
the sixth addition) and row 126 two French (Napoleon and Louis XIV, the fourth addition). The battery `TWENTY_SEVENTH`
is `run2457 + k`, on `BATTERIES`, off `SPENT`, with its seam walk and an empty `FALLBACK` row;
`a_battery_s_rows_are_the_row_rule_s` holds it to residue 6 at the Huge size, and the Huge map's next is residue 16.
`repin_held.py` finds its rows by run (`REPLAYED`, 2457 to 2464), and `NEWEST` is the twenty-seventh's table.
`ORDINALS` names the twenty-eighth.

**As found, 4 of 8 whole** (`TWENTY_SEVENTH_LINE` (0, 0) → (4, 8); runs 2457 to 2464, `docs/RUNS.md`; scored on the
trunk of the hour, `a44c078f8`). Each row's first parting, ours then theirs:

| row | map, start age | run | states | whole | first parting |
|---|---|---|---|---|---|
| 6 | Great Sahara, 0 | 2457 | 24,001 | 12 | none |
| 26 | East Indies, 8 | 2458 | 24,001 | 1 (walls) | units 5611 (1311697489, 2014461242); ammo, groups, guys, leaders and world 5611, builds 5619 |
| 46 | East Indies, 0 | 2459 | 7,435 (closed on 7434) | 1 (walls) | units 5607 (282931158, 3111169489); groups, guys and world 5607, ammo 5611 |
| 66 | East Indies, 4 | 2460 | 6,917 (closed on 6916) | 12 | none |
| 86 | East Indies, 5 | 2461 | 11,482 (closed on 11481) | 1 (walls) | units 4585 (2854629649, 1597321461); groups 4585, ammo and guys 6397 |
| 106 | East Indies, 7 | 2462 | 24,001 | 1 (walls) | units 5529 (2312830807, 3872063574); ammo and guys 5529, deaths 5530 |
| 126 | Great Lakes, 0 | 2463 | 11,934 (closed on 11933) | 12 | none |
| 146 | Great Sahara, 0 | 2464 | 10,959 (closed on 10958) | 12 | none |

- **Four rows whole as found**: row 6 to 24,000 and three to the original's close (66, 126, 146). Lines 52 of 96;
  reach 62 % of states, 94 % of the first 6,001. The Huge map's ten batteries read 1, 1, 4, 4, 6, 4, 6, 7, 7 and 4 of
  8 as found, the eighteenth to the twenty-seventh.
- **Every parted row is an East Indies game**, and three of them part inside 82 states of one another: row 106 on 5529,
  row 46 on 5607 and row 26 on 5611, each with units first and walls whole to the close. Row 86 parts first, on 4585,
  on units and groups alone; its other lines hold to 6397. Whether the three near 5600 share a mechanism is not read
  (no leaf before the last pin).
- **The solve** (`tools/adler_solve.py` on row 86's units at 4585, item 5245's journal): `da 65493 db 46336`, three
  one-byte fits (range 8513 record 110 `guy[5]` 170 → 142; range 19259 record 90 `guy[146]` 32 → 4; range 26485
  record 80 `who..y_internal[3]` 55 → 27), 329 two-adjacent-byte fits, no drop or revert fit; the line's bytes go
  544,032 → 543,186. A fit is a candidate, not the parting.
- **The game's end** (`GAME_END` (105, 105) → (108, 110); `ENDS` with run2459 to run2461, run2463 and run2464): rows
  66, 126 and 146 end on the original's tick, the human defeated (`defeated` 0x01, defeat type 0) on each. Row 46 is
  not over in ours by the original's close on 7434: it parted on 5607, and no slot is won or defeated in ours. Row 86
  is over in ours on 9741 against the original's close on 11481, the human defeated: it parted on 4585.
- **The strata** (`AS_FOUND_BY_START_AGE`): first-age (48, 71) → (51, 75), rows 6, 126 and 146 whole and 46 parted;
  later-age (31, 81) → (32, 85), row 66 (age 4) whole and 26 (age 8), 86 (age 5) and 106 (age 7) parted.
- **The takes' length and size.** Run2457 to run2464 ran 06:23 to 09:01 −05:00 on 2026-12-14, one at a time, every
  one on lane 1 with a 600 s stall limit, every one `success`; run2463 relaunched once on a Wine page fault 35 s in.
  The three that ran to 24,000 took 1,734 to 1,856 s; the five that closed early, 503 to 1,095 s. The disk read 181 GB
  free at the first launch and 156 GB at the last game's end, each tree compressed in place after it was filed
  (`archive_compress.py`, one named tree).

**What is not established.** Why rows 26, 46, 86 and 106 part: no leaf is read before the last pin (DECISIONS 170
§4); the solve names candidates, not the parting. The seam walk (`held_seams`) was not run over the takes, on 5126a's
ground.

## 125. Game end: row 93 is Armageddon, row 88 a capture by a dead shooter's round

Item 5246's first act. `GAME_END` stands at 102 of 105; no score moved (DECISIONS 134 §9). Both rows are whole on
all twelve lines to the original's close. The end is decided on the tick `l` that no set dumps, so the
instruments are each take's `cover=1` first-entry coverage on `l` and an env-guarded probe of ours (reverted whole).

**Row 93** (run2428, the twenty-fourth, Great Lakes, start age 6; theirs closes on 7474). Theirs' coverage on 7474
enters `Game::defeat_all@00592aa0`, `Leader::defeat_by`, `Leader::defeat`, `Armies::leader_defeated` and
`Game::check_victory` for the first time in the game. It enters no `City::capture` and no `lost_a_city`.
`GameDaemon::process_victory@00730ef0` calls `defeat_all` at its head only when `get_armageddon() <=
game->armageddon`, so theirs' count reaches the limit on the state that tick reads. On ours (`Nukes::armageddon`
against `Sim::get_armageddon`), the count is 0 until 2845. It is 56 on 7454, 59 on 7472 and **60 of 60 on state
7474**, with no slot defeated and the game not over through 7478. Both sides hold 60 of 60 on 7474. The count is
on no checksum line, and theirs' value is the coverage's predicate, not a dump. Ours lacks the world's end, which
`Sim::check_victory`'s SEAM names: the count is carried and its end is not built.

**The build owed, row 93** (built by item 5249, §128). It goes at the head of ours' `process_victory` (`Sim::tick`, ahead of
`process_victory_wonder`). When `get_armageddon() <= armageddon`, `defeat_all` runs: borders recalculated, and
every slot with `flags & 1` and `flags & 0x42 == 2` is marked `0x80` and given `Leader::defeat(8, -1, 0)`, then
`compute_score(1)`. The defeat's tail asks `check_victory`. Past its latch, `check_victory`'s winner walk runs
only while `game->armageddon < A`, so it declares no winner and the game is over (`docs/LEADERS.md` §10.2).
`compute_score`'s zeroing after Armageddon (§18.2) rides with it. Killer: row 93 over on 7475 with every seat
defeated by type 8 and none won. A mutation that leaves the gate unread is not over by 7474 + 64.

**Row 88** (run2439, the twenty-fifth, East Indies, start age 2; theirs closes on 6157). Theirs' 6157 enters
`Cities::capture_city`, `City::capture`, `Leader::lost_a_city`, `Leader::lost_capital`, `Leader::defeat_by`,
`UnitData::get_capture_value` and `Build::swap_team` for the first time. Its draws put the capture inside
`Objects::inc_time`, after the units' `Guy::inc_time` and an `Ammo::init` from
`GraphicEvents::execute_game_events`, and before the farms' `Farms::inc_time` (draws 1275 to 1297: the five
`Farms::add_animals` triples under `Build::activate < capture_city`, then `capture_city+0x1941 <
Build::check_capture+0x729`). Ours on 6157 asks `Sim::check_capture` on who 0's capital `0/2000` (city 6, at
zero) with the captor who 1's `1/106`. That captor is **dead in ours**, and the wrapper's first line refuses a dead
captor. On 6158 a live `3/27` takes the city, and ours is over on 6159 with the human defeated.

`Object::do_damage@0064a480:1319`–`:1322` passes the attacker's own `+0xa`/`+0x9` to
`Build::check_capture@006276a0`. Its captor gate reads `objects[who][o]` by its data alone: the type's `+0x218`
domain 0, vslot `+0x18`, `units[who][o] + 0x68 & 1` clear, vslot `+0x120`, and the type's `+0x1e4 & 0x8000000`
clear. It asks no vslot `+0xc` and no liveness, so a round landing after its shooter died still captures in theirs.
Ours' `SimCapture` already keeps a dead captor out of the cell chain, as theirs' removed object is.

**The build owed, row 88** (built by item 5249, §128). `Sim::check_capture` stops refusing a dead captor. Only a record with no city still
refuses. The rest of the steps read the captor's type, mark and attack, as theirs do. Killer: a city at zero whose
last attacker's round lands after the shooter died is captured on that tick. Row 88 is then over on 6158. Whether
the slot `1/106` was reused by 6157 is not read. If it was, theirs' captor is the newborn's data, and ours' shooter
`Obj` names the dead record (item 5244's open slot).

**What is not established.** Theirs' Armageddon count is read off the coverage's predicate only, and no packet
holds `Game+0x6e0`. The flags `0x42` test (bit 1 live, `0x40` defeated) is ours' reading of `Leader::defeat`'s
writes. Whether `1/106` is the shooter of theirs' capturing round, and not another attacker that tick, rests on
ours' call. The draws place theirs' capture in the round's arm but do not name the shooter.

## 126. Parity held out, twenty-sixth: row 98 from 9155, a swap's copy born past its hits is an open slot, built (item 5247)

Great Lakes, run2451, `item5241-row098-24000.rcx`, scored off run2455's ranges (9151 to the close). Built off §123's
term, which item 5244 read at the address. **Score: row 98 is whole on all twelve lines to 10,976, the game's own
close**, so the twenty-sixth comes 8 of 8 and joins `SPENT`. Held out goes 199 → 200 of 200 and `Parity:` 207 → 208
of 208.

**The rule.** This crate reads `SubObjectData::flags & 1` as `health > 0` (`Unit::alive`). The two part on one
object: a `Unit::swap_team@006118d0` copy of an active figure, whose copied `damage` (`:54`) is at or past its new
owner's hits. The copy takes the old record's `flags` but `0x40` (`:59`, `:63`) and is set down (`:77`), so it is
open, threaded and on the map at `health ≤ 0`. `Unit::open_past_hits` carries that bit. `copy_figure` sets it
(`active && health <= 0`), and `close_count` (`Unit::close`'s head) clears it. `Unit::open()` is `health > 0 ||
open_past_hits`, and every reader that asks the slot's bit and never hit points reads it:

| reader | the original's test | ours |
|---|---|---|
| `Ammo::check_hit`'s `find_unit@0065ca80` | vslots `+8` (`is_active`) and `+0xbc` (`is_on_map`) | `check_hit`'s filter |
| `Sim::slot_live`, `active`, `struck` | `flags & 1` (`take_damage`'s head, `hit_target`, the splash walk) | the unit arm of each |
| `Objects::inc_time@0065db70` | `(*(byte *)(obj + 8) & 1) != 0`, before vslots `+0xa0` and `+0x154` | `units_inc_time`'s gate |
| `swap_team`'s own branch at `:72` | the copy's `flags & 1` | `copy_figure`'s `active` |

The 304 other readers of `alive()` are unchanged. None of them is on this row's path.

**The value diff, 9155.** Before the build, `print_ranges … run2455/map-14 9154 9155` printed 45 ranges (§123's
table). With `check_hit`, `slot_live`, `active` and `struck` built, 12 ranges were left. Theirs' deaths record 25 was
now made in ours, but its `cur_anim` read 17 against 18. Ammo slot 17's `land_x`/`land_y` read 3517/39917 against
3460/40008, and five guys' `end_time`/`cur_anim` parted. So ours was one draw short. A probe (`RON_PROBE_5247`,
committed and reverted whole) printed ours' sites on tick 9154. Ours spent 187 game-stream draws and theirs 188
(`report.py … draws 9154`, the `game` rows). The one missing was a `Guy::set_anim+0x97a < Guy::inc_time+0x271`
ahead of `Ammo::init`. Ours' `units_inc_time` marked `5/39` and skipped it on `!alive()`. With the inc_time gate on
`open()`, ours spends 188 draws, `Unit::close+0xcb6` reads 46395 on both sides (odd, `cur_anim` 18), and
`print_ranges … 9154 9160` prints **0 ranges differ**. The score test then read `agreed [10976; 12]`, `first []`.

**Killer.** `a_bribed_copy_past_its_hits_dies_to_the_round_landing_on_its_point` (`combat/fight/tests.rs`): a
bribe makes a copy at −24, its clock runs under `guys_inc_time`, `hit_target` refuses the closed target,
`check_hit` finds the copy, and `land` kills it with one `dtype` 2 deaths record. It was mutated three times through
`tools/mutate.py`, and each failed: `check_hit` back on `alive()` (at the `find_unit` assertion),
`units_inc_time` back on `alive()` (at the clock assertion), and the open bit never set (at "open on the map").

**What is not established.** Item 5244's parked 5244a stands: what theirs does with such a copy when no round meets
it. In particular, whether `Unit::process` (whose gates this build leaves on `alive()`) runs for it, and whether the
units line prints it. No capture on disk holds a copy that lived past its birth tick. The converse also stands: a
copy of an *inactive* figure whose new hits exceed its damage is born with `health > 0`, and so reads as open here,
where theirs' `flags & 1` is clear. That path is unchanged by this item and untested.

## 127. Parity held out, twenty-third: row 103 from 15901, the census's territory loop admits a defeated leader (item 5248, the first act)

East Indies, run2410, `item5212-row103-24000.rcx`, read off run2443's ranges. **No build: the first act ended past
the context cap (DECISIONS 134 §9).** It names the leaf at the address with both sides' values, and the build is the
next item's.

**127.1 The word is `min_other_team_terr`, not `effective_pop`.** `print_ranges … run2443/map-18 15901 15901`: one
range parts, leaders record 4, `who..ally_mask` byte 2528, ours `0x4b`, theirs `0xc9`. The range opens on `who`
(`+0x8`; record 4's first word reads 4), so byte 2528 is `+0x9e8`, `min_other_team_terr`, a 4-byte word: ours 587,
theirs 713. §121.4 read the byte as `+0x9e0` (`effective_pop`), and its premise and hypothesis fall with that.
`effective_pop` agrees on every record. Neither side has written it since 10202, because ours' only toggle is the file's `toggled`
package on 10202 (a stream probe printed one) and `production_ai@006c1960:15` bails on `ai_off` before its write.

| record | `territory` (`+0x9d8`) | `my_team_terr` (`+0x9ec`) | `min_other_team_terr` on 15901, ours / theirs | `leader_flags` |
|---|---|---|---|---|
| who 0, 2 | 268, 445 | 713 | 587 / 587 | 7, 3 |
| who 1, 3 | 264, 708 | 972 | 587 / 587 | 3 |
| **who 4**, 6 | 558, 819 | 1377 | **587 / 713**, 587 / 587 | 3 |
| who 5 (`defeated_by` 4), 7 (`defeated_by` 6) | 525, 62 | 587 | 713 / 713 | 65 |

Both sides agree on every field above on 15900. Who 5 fell to who 4 on 15897. Who 4's sweep runs on 15900 in ours,
and its step machine is armed on 15901.

**127.2 The leaf: `plan_strategy`'s territory loop reads `leader_flags & 2`.** `Leader::plan_strategy@006b9620:159`–`:181`
zeroes `+0x9e4` and `+0x9e8`, then walks all eight leaders. It admits leader `i` when `i != who`, `leader_flags & 2`
is set, its `who` differs, and the two are not allied both ways (`+0x74[who] != 2 || +0x74[i] != 2`). Then it folds
`get_team_terr` into the max (`other_team_terr`) and the min (`min_other_team_terr`, where 0 means unset).
`Leader::defeat@006ecb00` writes `leader_flags = (f & ~2) | 0x40`, so a defeated leader leaves the loop. Who 5 and who 7
print 65. Ours' `Sim::census_territory` (`ai/ai_census.rs`) keeps item 368's reading: every leader the roster holds,
with no flags test. That reading held until a defeat. Ours folds team {5, 7}'s 587 into who 4's minimum; theirs stops
at {0, 2}'s 713. `other_team_terr` is the max, and {4, 6} is who 4's own team, so who 4's max (972) is not touched here.

**127.3 The build owed.** In `census_territory`, skip `i` when `self.leaders.defeated[i]`. That is ours' `leader_flags
& 2` (`checksum/leaders.rs`, `leader_flag_words`: bit 2 is `!defeated`, and an unseated slot holds `0x2000000` alone). The
skip covers both folds. Killer: two computer teams and a third team, one of whose leaders is defeated. The sweep
after the defeat reads `min_other_team_terr` as the live team's, not the defeated team's smaller one. `get_team_terr@006d62e0`'s
ally test reads `leader_flags & 1`, which a defeat keeps, so `team_terr` is unchanged.

**127.4 Read on the way, no score.** A captured building's queue is not carried. `Build::swap_team@00628210` calls
`clean_queue(this, 1)` on any building that is not a library (`is(0x1b3)`), and the captor's copy is a fresh
`Objects::init_build` (`Wall::swap_team@00640c00`), whose `BuildData` writes `queued` 0. `Leader::queued_units@006ce000` loops over
`BuildData::queued` (`+0x82`, a byte) and reads entries bounded by `build_queue.queue_size` (`+0x88`), with
`TYPE_NONE` past it. It sums `UnitTypeData::control_cost` (`+0x2f0`), which ours reads as `price.pop`.

**What is not established.** ~~Items' parting on 20332 (§121.5) is not re-read against this word. That the build moves
the row's first parting past 15901 is a supposition: no build was run.~~ Answered by §129: built, the row's first
parting moves to 16116, and items' 20332 stands. `team_style == 7`'s neutral arm and frame 0's
team arm of `get_team_terr` stay the seam `team_terr` names.

## 128. Game end, built: row 93's world's end and row 88's dead captor

Item 5249, the build of §125. **`GAME_END` 102 → 104 of 105** on its own base, **103 → 105 of 105** merged with item 5247's row 98 (`diff/game_end.rs`): every game the original closes ends on its tick in ours. Both rows are whole on all twelve
lines to the original's close (§125), so no held-out line moves and the score is the end alone.

| row | run | theirs' close | ours before | ours now | `ENDS` |
|---|---|---|---|---|---|
| 93 | 2428 | 7474 | not over through 7474 + 64 | over on 7475; `defeated` 0xff, `defeat_type` 8, none won | (0, 0, −1, −1) → (0, 255, −1, 8) |
| 88 | 2439 | 6157 | over on 6159 (`3/27` captures on 6158) | over on 6158; `defeated` 0x01, `defeat_type` 0 | (0, 1, −1, 0), unchanged |

**Row 93, the world's end.** `GameDaemon::process_victory@00730ef0` opens with `get_armageddon() <=
game->armageddon` → `Game::defeat_all@00592aa0`. Ours does the same in `Sim::process_victory_armageddon`
(`crates/sim/src/leaders/endgame.rs`), called from `Sim::tick` ahead of the wonder and territory arms.
`defeat_all` walks the eight slots in order. Every seated, live and undefeated slot (`flags & 1`, `flags & 0x42 ==
2`) is marked `0x80` and given `Leader::defeat(8, -1, 0)`. Every seated slot then takes `compute_score(1)`. The
first defeat's tail reaches `Game::check_victory@005926b0`. With the human gone, it latches, and past the latch its
winner walk runs only while `game->armageddon < A` (`A` is `get_armageddon` inlined). The gate's false arm jumps to
`0x59299a`, `or byte [ebx+0x822], 0x40`: semaphore[2], the game over. The listing settles this where the
decompiler's reused `puVar1` reads semaphore[0]. So nobody wins and the game ends. The later slots are still
defeated, because the latch returns `check_victory` and not `defeat`. **`compute_score`'s Armageddon arm** (§18.2)
rides with it. Each part zeroes its own words at entry and recounts nothing. `compute_unit_score@006bc500` zeroes
`score_units` and `score_units_2` ahead of its gate and runs only on a dirty bit. `compute_score` then zeroes every
leaf but `score_units_2` (`+0x28`). So `score_units_2` keeps its value unless a dirty recount ran.

**Row 88, the dead captor.** `Sim::check_capture` (`crates/sim/src/cities/capture.rs`) no longer refuses a dead
captor. Only a city building with no record still refuses. `Object::do_damage@0064a480:1319`–`:1322` hands the
attacker's own slot. `Build::check_capture@006276a0`'s captor gate reads the slot's data (type domain, vslot `+0x18`,
the decoy bit, vslot `+0x120`, the type's `+0x1e4 & 0x8000000`) and asks no liveness. Ours reads the same
words off the dead record. `SimCapture` keeps the dead captor out of the cell chain, as theirs' removed object is,
so it weighs nothing. On 6157 who 0's capital `0/2000` falls to `1/106`'s round, and the human's last city with
it: over on 6158.

**Killers.** `leaders::endgame::tests::armageddon_defeats_every_seat_by_type_eight_and_nobody_wins`: one short of the
count nothing happens; at the count both seats are defeated (type 8, stamp 7474, no captor), none won, the game
over, and the score zeroed but `score_units_2`. `tools/mutate.py` dropping the gate in `check_victory` (the human
falls first, the last computer takes the conquest): held, exit 101.
`cities_tests::a_round_whose_shooter_died_captures_a_city_at_zero`: three live hoplites and a dead shooter's round
take a city at zero. The mutation restoring the liveness refusal: held, exit 101. On the walk, `GAME_END` is
the killer of the frame call: without it row 93 is not over by 7474 + 64 (the base's 102).

**What is not established.** Whether slot `1/106` was reused by 6157 in theirs is not read (§125). Ours' dead
record's data agrees with what the original's gate reads, which is enough for the row to end on its tick, but a
reused slot would make theirs' captor the newborn's data (5249a). `recalc_borders` (in `defeat_all` and
`check_victory`'s latch) and the `0x80` mark are not carried. Nothing ours steps past the end reads them. Theirs'
Armageddon count is still the coverage's predicate alone; no packet holds `Game+0x6e0`. The flags `0x42` test is
read as ours' `defeated`, the same walk `Sim::victory`'s cascade uses.

## 129. Parity held out, twenty-third: row 103 from 15901, a defeated team's territory, built (item 5250)

East Indies, run2410, `item5212-row103-24000.rcx`, scored on run2443's ranges. No take: run2443 holds every line's
ranges to the close.

**129.1 The build.** `Leader::plan_strategy@006b9620:159`–`:181` admits leader `i` into the `other_team_terr` and
`min_other_team_terr` folds only while `leader_flags & 2` (read again at the address: `(*(byte *)pLVar27->list & 2) !=
0`, the loop's first conjunct after `i != who`). `Leader::defeat@006ecb00` clears that bit. `Sim::census_territory`
(`ai/ai_census.rs`) now skips `i` when `self.leaders.defeated[i]`. That is ours' `leader_flags & 2` (`checksum/leaders.rs`,
`leader_flag_words`). The skip covers both folds. `get_team_terr`'s ally test reads `leader_flags & 1`, which a defeat
keeps, so `team_terr` and `my_team_terr` are unchanged.

**129.2 The killer.** `a_defeated_leader_leaves_the_census_territory_folds` (`ai/ai_census/tests.rs`) uses three
two-leader teams: 713, 1377 and 587. Before any defeat, team 1377's census reads (1377, 713, 587). With one of the
587 team's leaders defeated, the live ally still brings the team's sum, and the minimum stays 587. With both defeated it is
713. Mutated off (`tools/mutate.py`, the skip in `census_territory` alone) it fails `left: (713, 587), right: (713,
713)`.

**129.3 The score.** `the_twenty_third_held_out_games_score_as_pinned_rows_83_and_103`: row 103's leaders line
moves 15901 → 16116 (`tools/repin_held.py --row 103 --write`). Every other line's first parting is unchanged: units 16937,
builds 16938, ammo 16938, deaths 16950, groups 16965, guys 16938, cities 17002, items 20332, goods 18478, world 16941.
The row's first parting is now leaders on 16116. Row 83 stays whole. **Items' 20332 (§121.5) does not mend**: the same
draw parts it on the same frame, so it is not downstream of this word. The value diff on 15901 is §127.1's: who 4's
`min_other_team_terr` now reads 713 on both sides (ours read 587).

**129.4 The next word, 16116.** `print_ranges … run2443/map-18 16115 16116`: one range parts. It is leaders record 5,
`who..ally_mask` byte 2540, so `+0x8 + 2540 = +0x9f4`, `retargets`: ours 0, theirs 1. Who 5 has been defeated since
15897 (`leader_flags` 65). Read on the way, not built: `Leaders::process_all@006ed2a0:18`–`:23` zeroes `+0x9f4`
only inside its `leader_flags & 2` gate, inline (the standalone `Leader::process` that repeats the head has no reference
in the executable). So theirs never zeroes a defeated leader's count. Ours zeroes every leader's at the frame's head (`core/frame.rs`, the income loop).
~~That gate alone cannot produce this parting, though. Ours zeroes at the head and the dump prints at the end, so ours'
0 means no who-5 retarget on 16116 in ours. Theirs' count first reads 1 on 16116, so theirs made one there.~~ It can,
and it does: theirs' count first reads 1 on 16115, as ours' does (§130.1).
~~**The direction: theirs counted a retarget** (`cavarch.rs`'s `retargets[who] += 1`, the `LAB_005fdb9e` arm) **for a
defeated leader's unit that ours did not.**~~ Measured false in §130.1: both sides count it on 16115. ~~The reset's gate is owed too, and it shows from the frame after.~~ The reset's gate
is the whole parting, built in §130.2.

**What is not established.** ~~Which of who 5's units retargets on 16116 in theirs, and why ours' does not, is not read.~~
Neither side retargets on 16116. Both count one on 16115, and the reset's gate alone parts the count (§130.1).
~~That building the reset's `leader_flags & 2` gate moves nothing by itself on 16116 is argued from the order of the
frame, not run.~~ Run: it moves the leaders line 16116 → 16944 (§130.4).

## 130. Parity held out, twenty-third: row 103 from 16116, a defeated leader's retarget count is never zeroed (item 5251)

East Indies, run2410, `item5212-row103-24000.rcx`, scored on run2443's ranges. No take: run2443 holds every line's
ranges to the close.

**130.1 The direction, measured: both sides retarget on 16115.** `print_ranges … run2443/map-18 16110 16117 --rec
leaders:5`, byte 2540 of `who..ally_mask` (`+0x9f4`, `retargets`), on the base:

| state | 16110–16114 | 16115 | 16116 | 16117 |
|---|---|---|---|---|
| ours | 0 | 1 | 0 | 0 |
| theirs | 0 | 1 | 1 | 1 |

§129.4 read the 16116 parting as a retarget theirs made and ours did not. **That hypothesis is dead.** Both sides
count one who-5 retarget on 16115, and both print 1 there. On 16116 ours zeroes the count at the frame's head and
theirs does not. No unit acts differently, so §129.4's first question has no answer to find: the 16115 retarget is
the same on both sides, and the units line agrees to 16937.

**130.2 The build: the reset's gate.** The export has exactly two writers of `LeaderData +0x9f4`.
`Unit::fight@005fd4d0:227` adds one. `Leaders::process_all@006ed2a0:23` writes 0 inline, inside the slot's
`(*(byte *)list & 2) != 0` gate (`:18`). (`Leader::init` and the `HotKeyGroup` constructor write the offset of
other types.) `Sim::tick`'s leader loop (`core/frame.rs`) now zeroes `retargets[who]` only when
`!self.leaders.defeated[who]`. That is ours' `leader_flags & 2`, the same gate `pop_issues`, the jam-threat
refresh and `gather` already sit behind. A defeated leader's count now only grows, so its surviving units meet
`fight`'s search budget (`retargets > 10`) and the collision ladder's `< 10` once enough retargets have
accumulated, as theirs do. `docs/COLLISION.md` §14's "zeroes it at the head of each leader's frame" is struck
through and points here.

**130.3 The killer.** `a_defeated_leader_s_retarget_count_outlives_the_frame_head` (`leaders/flag_bits_tests.rs`):
leader 1 defeated, counts 3 and 1, one tick, `(0, 1)`. Mutated back to an unconditional reset (`tools/mutate.py`,
`if !defeated` → `if true`), it exits 101: `left: (0, 0), right: (0, 1)`.

**130.4 The score.** On the built tree record 5 reads 1 on both sides on 16115, 16116 and 16117, and 0 ranges
differ over the window. `the_twenty_third_held_out_games_score_as_pinned_rows_83_and_103`, re-pinned with
`tools/repin_held.py --row 103 --write`:

- **Leaders 16116 → 16944**, and the row's first parting 16116 → **units 16937**.
- **Items 20332 → 20402.** §121.5's draw on 20332 no longer parts there, but 20332 lies behind 16937 now. Which
  term moved it is not read.
- Cities 17002 → 17042, builds agreeing 16953 → 16955.
- **Groups 16965 → 16961 and goods 18478 → 17875 part earlier.** Both lie behind the row's first parting on
  16937, and are named here as regressions by consequence.
- Units 16937, ammo 16938, guys 16938, deaths 16950 and world 16941 do not move. Row 83 stays whole.

**130.5 The next word, 16937.** `print_ranges … 16933 16937 --all`: one range parts. It is units record 31, who 5's
slot 4481, `TypeIndex` 271, at (61992, 20352). Its `order.attack` `mandatory` reads ours 1, theirs 0, with
`new_ord` 1 on both sides. Another defeated leader's unit takes a new attack order, and ours marks it mandatory.
Its issuer is not read.

**What is not established.** Which of who 5's units retargets on 16115 is not named, because both sides agree on it.
Why items' 20332 parting moved to 20402 is not read either.


## 131. Parity held out, twenty-seventh: row 46 from 5607, a second army's march takes a shared record whole (item 5252, the first act)

Row 46 (East Indies, the first age's start; `item5245-row046-24000.rcx`) parts first on 5607, on units, groups, guys
and world. **No score moved**: this is the first act, landed under DECISIONS 134 §9 at 235 k with no build begun. The
twenty-seventh joins `SPENT` with the build's leaf test (`a_battery_with_a_row_s_leaf_test_is_spent` keys on one).

**The take**: run2465 (`docs/RUNS.md`), every line's ranges from 5603 to the original's close on 7434.

**The draws agree through the word.** Ours' draws by phase mark (a probe, reverted whole), against
`report.py … run2459 draws`: trace frames 5604 to 5608 agree draw for draw, every mark's starting seed equal (116
game draws on 5606, 355 on 5607, 197 on 5608), and 5606's five `Army::find_target+0x7df` draws are among them. The
first draw delta is frame 5609 (state 5610): theirs 444, ours 443, the extra a last `Farms::inc_time+0x1ae` at the
farm pass's tail, downstream of the word. So 5607 is a value parting with no draw behind it.

**The value diff on 5607** (`print_ranges … run2465/map-18 5604 5607 --all`; 5604 to 5606 agree), ours | theirs:

- **groups record 391** (who 6, nine members `57 59 63 58 66 73 79 80 99`, list equal): `army` 0 | 1, `form` −1 | 0,
  `ox`/`oy` 0/0 | 47278/13254, `o_angle` 0 | 165478400, `order_num` 0 | 1, `form_num` 0 | 9, and theirs' `off_x`,
  `off_y`, `curr_x`, `curr_y` written for the nine.
- **units 58, 66, 73, 79, 80, 99** (who 6 Slingers, `TypeIndex` 82, land): `flags` 1 | 17, `stance` 0 | 3,
  `dest_angle` 1086586880 or 1295384576 | 165478400, `tolerance` 384 | 0, `orders_x`/`orders_y` near (26760, 5688)
  | near (47544, 13320) (58: 26760/5688 | 47688/13368). Ours keeps the `MOVE_TO` near (26760, 5700) each held on
  5604; theirs replaces it with the march (58: `orders.count` 0 | the march's own; 79, 80, 99: `order.node` 0 | 5).
- **units 59 and 63** (the squad of `6/57`): `unit_masks` 0x940002 | 0x840002 and the march's `dest_x`/`dest_y`
  (59: 26543/5895 | 26466/6017). Both sides march them to the same origin (47278, 13254), `off_x`/`off_y` equal;
  the slot each takes in the formation differs.
- The guys rows of the eight and two world cells follow.

**Which side acted: both, on one army, with different reaches.** `RON_DEBUG_ARMIES` on ours: who 6 holds **two
armies on pool slot 7** (record 391). Army 1 (target `build 7/2010` at (47712, 13152), status 22) took the squad
`6/57`, `6/59`, `6/63` on 5509; on 5510 a new army 0 (status 1, at (23904, 7776)) was made on the same slot with the
same squad, and grew the record to nine on 5527 and 5543. Record 391 agrees on both sides through 5606 with nine
members and `army` 0, so the original holds this sharing too. On tick 5606 ours' army 1 goes status 22 → 18 and
`num_units` 1 → 3: it marches its own list, the three. Theirs' record reads `army` 1 and `form_num` 9 on 5607.

**The term.** `GroupData +0x8 army` has three writers in the export: `Army::add_group@006f8c00:56` (the army's
number), and `Army::remove_group@006f8b50:35` and `Group::clear` (−1 each). So on tick 5606 theirs' army 1 ran
`Army::add_group(391)`, whose one caller is `Army::add_unit@006f9f40:41`, the push arm (`Group::clear` on a local
group, `Group::add`, `Groups::push_group`, then `add_group` on the index it returns). `add_group` adds the record's
whole `num` to the army's count (`+0x10`) and writes the army's number into the record, so army 1 holds the record
whole, all nine, and its march forms them (`form_num` 9). Ours' army 1 holds its own `units` list, the three, and
its march neither reaches the other six nor writes record 391.

**What is not established.** Which unit army 1's `add_unit` was called for on 5606, and from which caller; whether
`push_group` handed back 391 because the unit's `+0x80` named it or by its equal arm (§122's); and the march's own
arm in `Army::do_marching@006f3df0` for status 22 → 18. Ours' `pool_army` and `army_join_record` (items 5131 to
5157) already model two armies on one index, linked and unlinked; whether army 1 is ours' unlinked one here is not
read. Rows 26 (5611) and 106 (5529), each parting on units first within 82 states, are not read: a leaf on either
asks `RON_DEBUG_ARMIES` for two valid armies on one pool slot at its word.

**The build owed** (the next item's): on a push arm's `add_group` onto an index another army holds, the pushing army
takes the record's whole list and writes its number into the record; its march then forms every member. Killer: two
armies of one player on one record, the second's push and march on one tick, and every member of the record marched
with the record's `army`, `form` and `form_num` the second's. Mutation: the march back on the army's own list.

## 132. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 133. Parity held out, twenty-seventh: row 26 from 5611, group 356's attack order theirs alone (item 5254, the first act)

**The take** (`docs/RUNS.md`, run2467): `item5245-row026-24000.rcx`, every line's ranges from trace frame 5607 to
10195, where the tracer's 20 GiB cap ends them; the game ran whole to 24,000 and agrees with run2458 on every frame.
**No build**: the item's context passed 200 k before the leaf was named (DECISIONS 134 §9), so this section is the
value diff, the direction and the next word.

**The value diff on 5611** (`print_ranges … run2467/map-18 5607 5612`; 5607 to 5610 agree). Ours then theirs, every
record on the frame; every differing unit is player 5's:

| record | field | ours | theirs |
|---|---|---|---|
| groups 356 (player 5, army 1, 22 members) | `order_num` | 9 | 10 (`think_frame` 5541 on both) |
| leaders 5 | `retargets` (`+0x9f4`, the range's byte 2540) | 0 | 9 |
| units 5/84, 5/91, 5/137, 5/140, 5/166, 5/167 (TI 104, group 356) | the head `ATTACK` on `1/92` (uid 130, a building of player 1) | flags 0, `new_ord` 0, `in_range` 1 | flags 4, `new_ord` 1, `in_range` and `ever_in_range` 0, `def_x/def_y` −1, `defensive` 0 |
| units 5/5 (TI 131), 5/61 (54), 5/100 (141), 5/127 (131), group 356 | position and orders | moving on: `orders_x/y` the move's point | halted: `orders_x/y` its own point, guy `stopped` 1, no orders |
| units 5/61, 5/71, 5/73, 5/74, 5/85, 5/90, 5/100, 5/124, 5/127, 5/150, 5/155, group 356 | `unit_masks & 4` (`in_danger`), guy `guy_flags & 0x20`, `idle` | clear, `idle` up to 50 | set, `idle` 0 |
| units 5/72, 5/123, 5/143, 5/145, 5/149, 5/154 (groups −1, 329, 333, 345) | record `flags` | 9 | 17 (`idle_latch` dropped, `cant_reach` set) |
| units 5/73, 5/89 | record `flags` | 9 | 1 (`idle_latch` dropped) |
| unit 5/134 (TI 296) | `cruising_alt` | 1600 | 1400 |
| ammo 6, 49, 65, 87, 102 | the landing (`land_x/land_y`, the spline) | | differ by a few to 150 |

**Who acted: theirs.** `1/92` stands on both sides (builds agree to 5618), and theirs re-issued group 356 the same
target: `Group::action_attack@00712490` steps `order_num` once, and its `QUEUE_FIRST` arm halts the movers;
`Unit::work@0060d180:301`–`:311` sets `in_danger` on a unit that works an attack order. `retargets` has one writer
that adds, `Unit::fight@005fd4d0`'s `LAB_005fdb9e` arm (grep of `field_0x9f4` over the export: `fight`,
`resolve_unit_collision`'s read, `Leaders::process_all`'s reset, `Leader::init`, the `HotKeyGroup` constructor), so
nine of theirs' fights took that arm on 5611. The units off group 356 that dropped their latch worked an order on
5611 in theirs (`Unit::work:270`–`:276`) and keep none at its end.

**The draw delta on 5611** (theirs' `report.py … draws 5611` on a cut of `rontrace.log`; ours by a probe of phase
marks, reverted whole): ours 525 game-stream draws, theirs 527. The first 302 agree site for site. Ours' 302nd is
unit `5/34`'s idle roll (`Guy::set_anim+0x97a < Unit::set_anim+0x56 < Unit::do_idle+0x7d`), and theirs takes a
second roll at the same site before `5/46`'s `Guy::move` draw. `+0x56` is `Unit::set_anim`'s first-figures loop,
so it is a second unit's `do_idle`, one of `5/35` to `5/45`. Ours draws nothing for those units. The idle
candidates with no order on 5610 are `5/37` (TI 50), `5/40` (220) and `5/43` (58), and their guys agree on 5610 and
5611. The ammo landings part after this draw.

**What is not established.**

- Which unit takes theirs' 303rd draw, and whether the halt it implies comes before or after group 356's order.
- The caller of theirs' `Group::action_attack` on group 356. `Unit::do_group_move@005e79a0`'s two hand-off arms need
  a collider or the 32-frame tick, and `5/5` has neither on 5611 (`collide` 0, `(5611 + 5) & 31` = 16). Other callers
  in the export: `Army::find_target`, `Army::engagement`, `Object::find_nearby_target`, `Unit::check_target_path`.
- Whether rows 46 (5607) and 106 (5529) part on the same mechanism. Their takes are their lanes'; this item read
  neither.

**The next word**: row 26 stays at 5611, units (and ammo, groups, guys, leaders, world) — 527 draws theirs against
525 ours, the first extra the 303rd. Its first act needs no capture: run2467 holds every line from 5607. A packet at
`RON_STATE_FRAME=5610`, with `Group::action_attack@00712490` and `Unit::fight`'s `LAB_005fdb9e` hooked over
`Objects::process_all`, names the caller and the unit.

## 134. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 135. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 136. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 137. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 138. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 139. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 140. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 141. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 142. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 143. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 144. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.

## 145. Reserved for the next item on the parity track

A stub the pass lands so two rows' sections never touch adjacent lines
(DECISIONS 184 §5): the booking assigns it by number in the queue's own
words and edits nothing here; the item's worker renames the heading and
writes the section in the stub's place.
