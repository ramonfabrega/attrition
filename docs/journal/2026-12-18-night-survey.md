# night-survey: 292 games of arbitrary lobbies, and the start is the population

*2026-12-18 17:10 to 2026-12-19 03:45 −05:00 · the `night-survey` row (e902f948), Opus 5.5 (`claude-opus-5-5`) ·
branch `worktree-att-night-survey` off `6125ab724` · no item number; settled by `steer`. The findings and the
tables are `docs/audit/2026-12-19-survey.md`; the running report is
`~/Library/Caches/attrition/night-1223/night-survey.md`; the data is `~/ron-survey/1223/`.*

## What was asked

A wide sample of games taken outside the gate, to say what the population of first partings is: a table and a
ranked list of distinct faults, never a battery. A hundred games by 05:00.

## What I built

`tools/survey.py` (tested by `tools/test_survey.py`, registered in `tools/offline_tests.py`) and one opt-in test,
`diff/survey_mint.rs`: the thirty-third's fighting recipe is `cfg(test)` and crate-private, so the mint lives where
it can call it, and `ledger.rs` names the file as no differ. The tool plans least-covered lobbies, drafts them with
the integration tree's client, mints them idle or with the fighting human, takes them on the pool's three lanes
(`battery_takes.sh`'s line, `away.sh` before each), scores them with `score_recording`, deletes a whole game's trace,
and takes a ranges window (`pass_takes.sh`) for each new signature. Everything lands in `survey.tsv` as it is scored.

## What happened

- **The first plan was aliased.** Breaking each round's ties by the batteries' count put each value in the same place
  every round: `REVEAL_MAP` 1 on every fourth game, and the human on every fourth game. Caught at the mint, with only
  s001 taken; the test that names it was red on the old planner.
- **Our client says why its start fails, before any take.** Its `the start:` lines (a map style with no composed
  chain, a refused map chain, an unwalked resource spread, an unloaded constant, an unbuilt unit kind) predicted the
  start's parting for every game that had them. From 18:50 the queue took the quiet starts first; from 01:15 the
  quiet starts at the base page's rules first, since the spread rule settings parted every one.
- **Three tools went stale or wrong under me and each cost a restart**: a window's run name held a slash
  (`pass_takes.sh` writes `wait-<run>.txt`); the integration tree's `score_recording` was refused by `check.sh probe`
  once its sources moved (17 rows rescored on this tree's build of the same commit); the scorer cached the plan before
  it grew. A take whose waiter was stopped is adopted by its receipt, so no restart lost a game.
- **`origin/main` moved the sim mid-survey** (night-perf merged at 01:05). I undid my own unpushed merge so every
  score stays on `6125ab724`'s sim, and took `origin/main` at the landing.
- **The disk held a lane at 01:29** (103 GB free against the brief's 105), mostly other trees' builds; the
  survey's own files were 9.6 GB. Two lanes went on once it recovered.

## The answer

**27 of 292 whole as found (9%).** 231 parted on the start (states 0 and 1), 34 in play. Where our client's start
says nothing, 27 of 119 came whole: 27 of 77 at the base page's rules, 0 of 42 under the spread rule settings. Every
game whose start complains of the map, units or resources parted on the start; 133 of them complain of the map or of an
unbuilt unit kind, and each of those printed places no object on our side. The clusters, each with its print or its refusal's words and one draft's path, are the audit document's.
The numbers are as of the landing commit; takes after it appended to `survey.tsv` alone.

## For the loop

- **Draft before booking.** `survey.py starts` reads every planned lobby's `the start:` lines in about a second
  each, with no lane: a lobby our start complains of is already known to part on the start.
- **A take's settings can stall the original**: `GAME_RULES` 10 did, twice on two games, 40 lane-minutes each.
- **A probe binary goes stale whenever its tree's sources move.** A long night's scorer wants its own build of a
  fixed commit, not the integration tree's.
