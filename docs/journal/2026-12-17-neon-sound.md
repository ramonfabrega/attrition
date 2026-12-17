# Neon sound run: `docs/PLAY.md` rows P7, P20 and P24

Gemini 4 Neon, branch `neon/sound-1220`, worktree `.claude/worktrees/neon-lab-1217`, base `222906a45`.
Scope: `docs/PLAY.md` sound rows **P7 → P20 → P24** per `opener-neon-1220.md`. `docs/QUEUE.md`'s `Play:` line is left untouched for the pass at merge (`the_play_list_is_as_pinned` is expected red on that assertion alone until merge).

---

## Row P7: No sound outlives the client, whichever way it exits

**State:** `held` by `audio::tests::no_sound_outlives_the_client` (`PLAY_ROWS` 19 → 20 of 26).

### Design
Previously `AfplaySink` spawned `/usr/bin/afplay` children directly and relied solely on `AfplaySink::drop` to kill them. Any exit that bypasses `Drop` (`std::process::exit(1)` in `main.rs`, `SIGTERM`, `SIGKILL`, or `panic = abort`) left `afplay` orphaned and playing multi-minute tracks (finding R6 / F12 in `pass-1216/neon-client-review.md`).

`AfplaySink` in `crates/client/src/audio.rs` now owns a single lightweight pipe-bound `/bin/sh` supervisor (`SUPERVISOR_SCRIPT`) with `stdin(Stdio::piped())` (`FD_CLOEXEC` by `std::process::Command`). All SFX and music player processes are spawned and tracked by the supervisor (also moving `fork+exec` off the event-loop thread). When the client exits for any reason — normal drop, menu QUIT, window close, Escape, panic unwind, `std::process::exit(1)`, `SIGTERM`, or uncatchable `SIGKILL` — the kernel closes the write end of the pipe, the supervisor immediately receives EOF (or `HUP`/`INT`/`TERM`/`PIPE`), runs `cleanup`, sends `kill -9` to every active music and SFX child, waits for them, and exits. `AfplaySink::drop` closes the pipe, reaps the supervisor, and joins its stdout reader thread. Zero `unsafe` code, zero new crate dependencies, and zero edits to `crates/client/src/main.rs`.

### Modules touched
- `crates/client/src/audio.rs`: pipe-bound supervisor in `AfplaySink`, `AudioEngine::with_bank_and_bin` (`#[cfg(test)]`), loud `skipping:` message in `sound_bank_loads_real_install_tables_and_decodes_clips`, and `no_sound_outlives_the_client` covering:
  - out-of-process `drop`, `panic`, `std::process::exit(1)`, `SIGTERM`, and `SIGKILL` (via self-re-exec `p7_child_entry` with both SFX and music children confirmed alive before exit);
  - in-process `catch_unwind` panic;
  - headless `Driver` exits: Escape on the lobby page, Escape menu `QUIT`, and window close (`App` drop).
- `docs/PLAY.md`: row P7 marked `held` by `no_sound_outlives_the_client`.
- `crates/client/src/play.rs`: `PLAY_ROWS` moved `(19, 26)` → `(20, 26)`.

### Seen red
Run on committed tree `efa6bd4df` with `RON_INSTALL=/Users/rf-studio/code/fun/attrition/game`:

1. **Disable supervisor `cleanup()` (`stop_children` → `:` in `SUPERVISOR_SCRIPT`):**
   ```
   python3 tools/mutate.py --timeout 120 --edit crates/client/src/audio.rs \
     'cleanup() {\n    [ "$cleaned" -eq 1 ] && return\n    cleaned=1\n    stop_children\n}' \
     'cleanup() {\n    [ "$cleaned" -eq 1 ] && return\n    cleaned=1\n    :\n}' \
     -- cargo test -p client -- audio::tests::no_sound_outlives_the_client --nocapture
   ```
   Red:
   ```
   thread 'audio::tests::no_sound_outlives_the_client' panicked at crates/client/src/audio.rs:1089:9:
   drop: sound child(ren) outlived the client: [9093, 9094] (all tracked: [9092, 9093, 9094])
   mutation: held — cargo exited 101
   ```

2. **Reproduce pre-fix Drop-only cleanup (`Drop` calls `self.stop_all()`, supervisor `cleanup()` disabled `stop_children` → `:`):**
   `drop` and `panic` pass; `std::process::exit(1)` fails red immediately:
   ```
   thread 'audio::tests::no_sound_outlives_the_client' panicked at crates/client/src/audio.rs:1090:9:
   exit1: sound child(ren) outlived the client: [14331, 14332] (all tracked: [14330, 14331, 14332])
   mutation: held — cargo exited 101
   ```

### P7 lane gate
`gate-neon-sound-p7b.log` on `39d3a8e06` (`--lane --tests audio:: play:: playfeel:: driven:: --test-threads 4`):

    Test summary: rondata ok 87 passed; clock ok 4 passed; rondata ok 0 passed; camera_packet ok 1 passed; camera_sweep ok 1 passed; render ok 69 passed; fixed ok 13 passed; client FAILED 395 passed / 1 failed; doc-tests fixed ok 0 passed; doc-tests render ok 0 passed; doc-tests rondata ok 3 passed
      failed: client::play::tests::the_play_list_is_as_pinned
    Lane verdict: red on the worker's own (1): client::play::tests::the_play_list_is_as_pinned
    Gate minutes: pins 0.0, offline 0.6, clippy 0.1, fmt 0.1, survey 0.0, guard 1.7, release 2.2; not reached: clock
    Gate steps: 7 of 8 ran (pins, offline, clippy, fmt, survey, guard, release); not reached: clock

The single red is `the_play_list_is_as_pinned` at `crates/client/src/play.rs:129` (`docs/QUEUE.md`'s `Play: 19 of 26` against `PLAY_ROWS = (20, 26)`), expected per `opener-neon-1220.md` until the pass moves `docs/QUEUE.md` at merge. All 6 `audio::tests::*` tests (including `no_sound_outlives_the_client`) and all 395 other `client` tests passed.

---

## Row P20: An order is heard, and an age reached

**State:** `held` by `audio::tests::an_order_is_heard_and_an_age_reached` (`PLAY_ROWS` 20 → 21 of 26).

### Design
The order and age-advance audio playback in `AudioEngine::on_order` and `AudioEngine::poll` was already merged, but had never been tested end-to-end through the player sink or seen red on either fault.

`an_order_is_heard_and_an_age_reached` attaches a recording mock player script to `AudioEngine` (backed by the install's `SoundBank` when `RON_INSTALL` is present, or a synthetic bank otherwise):
1. Drives the headless window (`Driver::game()`), right-clicks open ground with a player-0 unit (`MoveTo` → `FOLLOW_ACK`) and with player-0's city (`GatherPoint` → `RALLY_POINT`), and asserts the player binary received the resolved `.wav` paths from the install's `soundglobals.xml` + `soundfiles.xml`.
2. Drives `AudioEngine::poll` over a `sim::Sim`, asserting silence on initial poll and repeated polls at age 0, then asserting `AGE_ADVANCE_PLAYER` (`ageadvanceplayer.wav`) is invoked once on `0 → 1`, stays silent on repeat at age 1, and invokes once more on `1 → 2`.

Zero edits to `crates/client/src/main.rs`.

### Modules touched
- `crates/client/src/audio.rs`: `RecordingPlayerFixture` and `an_order_is_heard_and_an_age_reached`.
- `docs/PLAY.md`: row P20 marked `held` by `an_order_is_heard_and_an_age_reached`.
- `crates/client/src/play.rs`: `PLAY_ROWS` moved `(20, 26)` → `(21, 26)`.

### Seen red
Run on committed tree `92d39b1e4` with `RON_INSTALL=/Users/rf-studio/code/fun/attrition/game`:

1. **Silence `AudioEngine::on_order` (`self.play_key(key);` → `let _ = key;`):**
   ```
   thread 'audio::tests::an_order_is_heard_and_an_age_reached' panicked at crates/client/src/audio.rs:1404:13:
   MoveTo order did not invoke player with /Users/rf-studio/code/fun/attrition/game/sounds/targetack.wav (got [])
   mutation: held — cargo exited 101
   ```

2. **Silence `AGE_ADVANCE_PLAYER` in `AudioEngine::poll` (`self.play_key("AGE_ADVANCE_PLAYER");` → `let _ = prev;`):**
   ```
   thread 'audio::tests::an_order_is_heard_and_an_age_reached' panicked at crates/client/src/audio.rs:1491:9:
   assertion `left == right` failed: expected 1 age sound, got []
     left: 0
    right: 1
   mutation: held — cargo exited 101
   ```

### P20 lane gate
`gate-neon-sound-p20.log` on `799de288e` (`--lane --tests audio:: play:: playfeel:: driven:: --test-threads 4`):

    Test summary: rondata ok 87 passed; clock ok 4 passed; rondata ok 0 passed; camera_packet ok 1 passed; camera_sweep ok 1 passed; render ok 69 passed; fixed ok 13 passed; client FAILED 396 passed / 1 failed; doc-tests fixed ok 0 passed; doc-tests render ok 0 passed; doc-tests rondata ok 3 passed
      failed: client::play::tests::the_play_list_is_as_pinned
    Lane verdict: red on the worker's own (1): client::play::tests::the_play_list_is_as_pinned
    Gate minutes: pins 0.0, offline 0.7, clippy 0.2, fmt 0.1, survey 0.1, guard 1.6, release 2.8; not reached: clock
    Gate steps: 7 of 8 ran (pins, offline, clippy, fmt, survey, guard, release); not reached: clock

The single red is `the_play_list_is_as_pinned` at `crates/client/src/play.rs:129` (`docs/QUEUE.md`'s `Play: 19 of 26` against `PLAY_ROWS = (21, 26)`), expected until the pass moves `docs/QUEUE.md` at merge. All 7 `audio::tests::*` tests and all 396 other `client` tests passed.

---

## Row P24: A unit answers an order in its own voice, and a fight is heard

**State:** `held` by `audio::tests::a_unit_answers_in_its_own_voice_and_a_fight_is_heard` (`PLAY_ROWS` 21 → 22 of 26).

### Reading and format specification
Read from `~/ghidra-projects/decomp` (`riseofnations.exe` private PDB symbols) and documented in `docs/FORMATS.md`, "The sound tables — `soundfiles.xml`, `soundglobals.xml`, `soundtypes.xml` and `sound.xml` (2026-12-17)":
- `SoundFileLookup::init@0097eb60` + `find_index@0097e9f0`: 597 `<SOUNDFILE>` elements (595 unique lowercase tags; first match wins), resolving basenames under `CAT_SOUNDS` (`sounds/`), which resolves the three bare `elephant*.wav` filenames.
- `SoundType::init_def_sound_types@00980770`, `Types::load_sound_tables@00668b90`, `SoundType::init_sound_type@00980040`, `lookup_cat_index@0097fef0`, `play@009805b0`: strips XML comments (the nine `DEF_*` blocks are commented out in the shipped file), binds each `UnitType` / `BuildType` via `<GRAPH>` (`UnitType::init@0061ab50` / `BuildType::init@00632340` field `+0x9c`), and loads 23 `SoundTypeCat` categories per top-level tag (339 unique top-level tags; first match wins on duplicate `SCHWARZENBERG`).
- Order voice selection: `GroupData::play_sound@0070d060` → `GroupData::find_leader@0070ccb0` (two-pass scan over alive members, movable first, lowest `FormData::type_cat@0072dfc0`, using `sim::groups::form::type_cat`), choosing uniformly among the category's `<FILE>` entries via a dedicated non-sim PRNG (`VoiceRng`, mirroring `SoundType::random`).
- Combat sounds: `Object::do_damage@0064a480` (`S_DO_DAMAGE_SIEGE` / `S_DO_DAMAGE_UNIT` / `S_DO_DAMAGE_CITY` / `S_DO_DAMAGE_BUILDING`), falling back to `Object::fire_ammo@0064c8b0` / `Guy::execute_events@005d99c0` (`S_ATTACK`), and `Objects::kill_guy@00659410` / `Unit::close@0060ee50` (`S_DEATH`), observed cleanly from `sim.combat.hits` and `sim.combat.deaths` in `AudioEngine::poll` with zero edits under `crates/sim`.

### Table lister counts
Verified at test time against `RON_INSTALL` (`docs/PLAY.md` §1):
- `SOUND_ORDER_VOICES`: **284 of 284** unit types with order-ack entries resolve to existing `.wav` files.
- `SOUND_COMBAT_VOICES`: **292 of 292** unit types with combat/death entries resolve to existing `.wav` files.
- `SOUND_BUILDING_VOICES`: **57 of 57** building types in `soundtypes.xml` resolve to existing `.wav` files.
- `SOUND_FILE_REFS`: **8,277 of 8,277** `<FILE file="..."/>` references in `soundtypes.xml` resolve through `soundfiles.xml` to existing `.wav` files on disk.

### Modules touched
- `docs/FORMATS.md`: added "The sound tables — `soundfiles.xml`, `soundglobals.xml`, `soundtypes.xml` and `sound.xml` (2026-12-17)".
- `crates/client/src/audio.rs`: XML comment stripping, `SoundTypeCat`, `parse_soundtypes`, `parse_rules_graphs`, `sounds/` basename fallback in `resolve_sound_path`, `VoiceRng`, `group_leader_unit_ty`, `AudioEngine::on_order_in`, `AudioEngine::poll_combat`, pinned table counts, P24 test `a_unit_answers_in_its_own_voice_and_a_fight_is_heard`, and P20 `Driver` check aligned with unit-specific `MOVE_ACK`.
- `crates/client/src/main.rs` (**isolated 1-line commit `4da753cc9`**): line 1658 changed `a.on_order(&order);` → `a.on_order_in(&order, self.world.runner.sim());`.
- `docs/PLAY.md`: row P24 marked `held` by `a_unit_answers_in_its_own_voice_and_a_fight_is_heard`.
- `crates/client/src/play.rs`: `PLAY_ROWS` moved `(21, 26)` → `(22, 26)`.

### Seen red
Run on committed tree `aae7264fa` with `RON_INSTALL=/Users/rf-studio/code/fun/attrition/game`:

1. **Disable unit-voice dispatch in `on_order_in` (`if self.play_tags(&tags)` → `if false && self.play_tags(&tags)`):**
   ```
   thread 'audio::tests::a_unit_answers_in_its_own_voice_and_a_fight_is_heard' panicked at crates/client/src/audio.rs:2284:13:
   Citizen did not answer in its own voice: expected one of ["/Users/rf-studio/code/fun/attrition/game/sounds/unit_sel_early_scout.wav"], got "-v\t0.75\t/Users/rf-studio/code/fun/attrition/game/sounds/targetack.wav"
   mutation: held — cargo exited 101
   ```

2. **Invert group-leader selection in `group_leader_unit_ty` (`cat < best_cat` → `cat > best_cat`):**
   ```
   thread 'audio::tests::a_unit_answers_in_its_own_voice_and_a_fight_is_heard' panicked at crates/client/src/audio.rs:2329:13:
   Mixed group did not answer in leader's voice: expected one of ["/Users/rf-studio/code/fun/attrition/game/sounds/militarybiped.wav"], got "-v\t0.75\t/Users/rf-studio/code/fun/attrition/game/sounds/unit_sel_early_scout.wav"
   mutation: held — cargo exited 101
   ```

3. **Silence combat polling (`self.poll_combat(sim);` → `// self.poll_combat(sim);`):**
   ```
   thread 'audio::tests::a_unit_answers_in_its_own_voice_and_a_fight_is_heard' panicked at crates/client/src/audio.rs:2384:46:
   index out of bounds: the len is 4 but the index is 4
   mutation: held — cargo exited 101
   ```

4. **Silence death sound on fatal hit (`if !death_played && hit.killed` → `if false && !death_played && hit.killed`):**
   ```
   thread 'audio::tests::a_unit_answers_in_its_own_voice_and_a_fight_is_heard' panicked at crates/client/src/audio.rs:2401:22:
   range end index 7 out of range for slice of length 6
   mutation: held — cargo exited 101
   ```

### P24 lane gate
- First attempt `gate-neon-sound-p24.log` on `b543d1399` stopped in `guard` on `blind::tests::the_blind_list_is_the_pinned_residue` (`SoundType::get_file_index` (at `0097fdf0`; the pass took the address out of the name here, since this line cited it again) was cited in `docs/FORMATS.md` and unreached by TRACES). Dropped that unused helper citation (`SoundType::play@009805b0` covers the same uniform pick and is traced) in `8b0dc1b1a` and merged `worktree-replan-pdb` (`0500e75dc`, items 5316 and 5313) cleanly at `2ffefe9ee`.
- `gate-neon-sound-p24b.log` on `2ffefe9ee` (`--lane --tests audio:: play:: playfeel:: driven:: --test-threads 4`):

    Test summary: rondata ok 72 passed; rondata ok 0 passed; clock ok 4 passed; camera_sweep ok 1 passed; camera_packet ok 1 passed; fixed ok 13 passed; render ok 69 passed; client FAILED 398 passed / 1 failed; doc-tests fixed ok 0 passed; doc-tests render ok 0 passed; doc-tests rondata ok 3 passed
      failed: client::play::tests::the_play_list_is_as_pinned
    Lane verdict: red on the worker's own (1): client::play::tests::the_play_list_is_as_pinned
    Gate minutes: pins 0.0, offline 0.7, clippy 0.2, fmt 0.1, survey 0.0, guard 1.7, release 3.9; not reached: clock
    Gate steps: 7 of 8 ran (pins, offline, clippy, fmt, survey, guard, release); not reached: clock

The single red is `the_play_list_is_as_pinned` at `crates/client/src/play.rs:129` (`docs/QUEUE.md`'s `Play: 19 of 26` against `PLAY_ROWS = (22, 26)`), expected until the pass moves `docs/QUEUE.md` at merge. All 8 `audio::tests::*` tests (P7, P20, P24 and unit tests) and all 398 other `client` tests passed.
