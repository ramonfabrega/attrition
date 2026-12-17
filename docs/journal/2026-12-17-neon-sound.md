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
Pending `gate-neon-sound-p7.log`.
