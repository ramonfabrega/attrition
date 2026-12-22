# The pass of 2026-12-22: the original starts again, a keypad built backwards, and a hit test that needs a grid

*2026-12-22 from 09:48 −05:00, the `steer` row (4d1447b1) on Fable 5.2.
`commander` (Opus 5.6, rows 1c6a7f61 then 65377b73) drained whole at
`c0671636f` (`gate-drain-1232.log`) after nineteen landings and handed
over in the same command. The pass spawned eight Opus 5.6 agents (four
readers, four builders) and one fork of its own row, and took seventeen
games and six ranges takes. `pass-1232/` below is `~/Library/Caches/attrition/pass-1232/`,
outside both archives. The pass before it is
`2026-12-21-fable-pass-forty-first.md`. Decisions in entry 209.*

## For Ramon

- **The original runs again.** The probe went at 10:10 on your word and
  sixteen more games followed it, under the lock. I do not know what the
  stall was; your login and the Documents consent are what changed.
- **The lock is Screen Sharing's**: the Mac locks within a second of
  your viewer closing, not on a timer. A take runs under it.
- **Your game is at the end of the day, on the app as built from
  481b08811**; when it is played, `python3 tools/against_original.py
  --app-commit 481b08811`, and the lane it needs is up.
- **The app is not rebuilt** (your word). This tip has the keypad
  built backwards in four places; item 5525 mends it first.
- **Neon and Astra have openers** (`handover/opener-neon-1222.md`,
  `opener-astra-1222.md`): Neon on where a landing's minutes go and a
  stalled game sampled; Astra on the keys' oracle generated from the
  original. Each starts on one pasted line once this pass has pushed.
- **The Codex trees' build directories are cleaned, on your word**
  (11:45): 22 GiB back, 160 GB free, the project about 211 of 220. The
  four trees and their branches stand, each clean.
- **The tranche**: nineteen landings in 8.2 hours, 205.85 USD at
  `lore`'s table (about 114 at Opus 5.6's own), no gate red.
- **What the pass changed**: parity has rows again. The two batteries
  are 7 of 8 and 4 of 8 as found, and the game whose human gives orders
  parts from the original at state 1721. F42 up; F09 down a sixth time.
- Stills: https://cdn.ramonfabrega.com/attrition/pass-1232/ (eleven; the
  three `drive-*` show a right click on the help button moving the Scout).

## What was measured

| what | measured |
|---|---|
| the row (`handover.py reap 65377b73`) | the commander's row stopped and forgotten, its watcher stopped |
| the lanes (`gates/tranche-1232-landings.txt`) | 21 sessions for 19 landings, 205.85 USD by `lore`, 10.83 a landing; 43.2 minutes a session, 12.7 working, 30.5 waiting (suite 12.4, script 7.8, gate 6.2); six sessions deep, one at 443 k |
| the gates (`gates/tranche-1232-gates.txt`) | 12 gates, all scoped, 0 red, 219.3 minutes |
| the acts (`pass-1232/acts.log`) | 09:53 to 10:28: 0 damaged, 0 standing; held score 199 tests, nothing moved; the draws battery as pinned; 3,385 tests re-timed, 6,918 s; the seam walk's one red read a battery with seven takes not yet made |
| the probe (`pass-1232/chain-probe.log`) | run2850, launched 10:10:29 with the screen locked and six test threads on the host; `wine.log` at DXVK's `info: Game:` by 10:10:42; filed 10:12:49 |
| the takes (`pass-1232/chain-{a,b}.log`) | sixteen more, 10:28:15 to 10:45:43, two side by side, every one filed: run2851 to run2857 (the thirty-seventh), run2858 to run2865 (the thirty-eighth), run2866 (item 5522's file) |
| the scores (`gates/pass-1232-builder-takes.md`) | the thirty-seventh 7 of 8 whole as found (row 2015: `builds` on 1801); the thirty-eighth 4 of 8 (2017 on 2733, 2019 on 14587, 2020 on 13855, 2021 on 1348); `GAME_END` 151 of 151 → 164 of 166; run2866: `leaders` on 1721, `units` on 2501, neither side over at 24,000; the seam walk 38 of 38, no hook only an open row enters |
| the leaves (`pass-1232/takes.log`, `pass-1232/leaves/`, `gates/pass-1232-builder-leaves.md`) | six ranges takes, run2867 to run2872, 11:37 to 11:47, each from four states before its parting; six leaves, no two on one field: a cleared queue's slot (2015), a city's type 414 against 415 (2021), a Farm bought two timber short (2017), an army's target (2019), a production value over a defeated leader's units (2020), a computer's own proposal (the human's file) |
| the readers (`gates/pass-1232-reader-{a,b,c,d}.md`) | 5 findings that block a row's move or a booked number as written, 17 fix-afters, 2 unsettled; one booked number wrong: `PRESSED` 310 is 308 |
| the ratification (`gates/pass-1232-ratify.md`) | 19 rows: 17 ratified at the address (6 run again on the original), 2 `FABLE:`; the ledger 1 → 18 open |
| the lock (`/usr/bin/log show`, 10:09:25 to 10:09:40) | `screensharingd` detaches the viewer at 10:09:37.128; `loginwindow` logs `SACLockScreenImmediate`, sent by `ScreensharingAgent`, at 10:09:37.341 |
| the stills (`pass-1232/look/`, `tools/drives/right-on-button.drive`) | the eight at rest are the last drawn set's to the byte; the drive boxes the Scout and right-clicks the help button (1883, 12) and the bar's collapse button (1910, 960): ours mints a `MoveTo` at each (`look/drive.txt`, frames 18 and 78) and the Scout walks, where the original issues 0 bytes (reader D's D1, run) |
| act 8's scan (`pass-1232/blind-refs.txt`) | `report.py <exe> refs -` over the 40 open rows: 0 dead; the four the tranche cited are `Console::check_nation_hotkey`, `Console::tell_no_war` and `Camera::set_zoom_to`, each called, and `ConsoleWin::on_key_down`, pointed at alone; none goes to the residue |
| the rubric (`docs/audit/rubric.tsv`) | unmoved: ported 748, replaced 331, open 561 |
| the inventory (`pass-1232/acts.log`) | exit 1: the project 232.8 GiB of 220, every class inside its own budget (the archives 135.1 of 140, the build trees 28.8 of 40, the caches 22.3 of 23), four Codex trees 22.6; 140.6 GB free against a floor of 100 |
| the windows (`lore limits`) | the week 44 % and Fable's 28 at 09:50; 45 % and Fable's 29 at 10:19 |

## The readers

Four Opus 5.6 readers by crate, reading only, each done in under ten
minutes, on the frame now kept as `tools/brief/reader-frame.md`. Three
ran the original's functions; one parsed the files and the executable.

- **A, the sim** (5508, 5515, 5516, 5520, 5510's arms): 37 rows of the
  original run under unicorn (`pass-1232/ra_arms.py`). The Silo and
  `lost_a_city` are as ours. Three arms are not: a building's strike asks
  the war test of every target; the Forbidden City's walk is bounded by a
  count; a spent missile never asks for the last unit. The widening of
  5515 is pinned by a count of 92 and names none of its 23 new rows.
- **B, the harness and the batteries** (5510's lister, 5513, 5518, 5521,
  5522): nothing in the seventeen files that the original should refuse.
  The 47 ways leave out the alliance that ends a game. 31 of 83 is exact;
  342 of 652 recounts right and no test pins it. `chat_set` and `ping`
  are a person's orders that reach the simulation and have no arm in our
  stream. The table of the 52 by reach is its last section.
- **C, the keys, the console, the chat and the end window**: the
  keypad's fold (entry 209 §2). F42 up; F38 and F41 held by one arm
  each, both run. 5497's two readings hold, now run. 108 of the 310 rows
  take their expected side from ours.
- **D, the mouse and the site's box**: F09's sixth fall and F06 with it;
  5503's predicate matches arm by arm. The 183 chains re-ran, 620 rows
  and none off, and no gate reruns them. Its proposal is the grid.

## Rulings

- **A stall before the window is sampled before it is relaunched**; the
  cause of 2026-12-21's is not established (entry 209 §1).
- **A rig enters at the window's procedure**; `PRESSED` is 308 by the
  original's route and stands as booked until 5525 (§2).
- **F42 to Provisional; F09, F06, F38 and F41 stay; F09's instrument is
  a grid** (§3).
- **A battery's page names its human's rule; 5522's file is taken as it
  stands and its rule goes on eight declared rows** (§4).
- **The supply**: 5525 to 5537 minted: the five open rows and the
  human's file first on parity, each with its leaf (5532 to 5537); 5523
  and 5524 stand behind 5525 on the client (§4 to §6).
- **The inventory's overage** was the Codex trees' build directories:
  put to Ramon, cleaned on his word, the trees kept.

## Built

Each seen red first; the reds are quoted in the builders' notes
(`gates/pass-1232-builder-{tools,takes}.md`).

- `tools/book.py`: the booking's commit is the tool's own, and a refusal
  behind a pipe leaves none. `tools/brief.py`, `tools/handover.py`: the
  week read before a brief is composed. `tools/release_gate.py`: a lane
  lands over the blind list where the base only added rows.
- `tools/brief/reader-frame.md`: the readers' frame, written in three
  passes' directories before it was kept.
- `docs/audit/2026-11-28-readings-1128.md`: section A-17.
- The takes' filing: `docs/RUNS.md`'s seventeen sections, the as-found
  pins of both batteries, `ENDS` 151 → 166 rows, `UNTAKEN` emptied, and
  the thirty-seventh's lister mended where the thirty-eighth's ends
  turned it red.
- The pass's own: this record; entry 209; the queue; `docs/LOOP.md`'s
  clauses on a build's note; `docs/ORACLE.md`, the stall's end; the
  tracks' paragraph; the journal's entry.

## Not done

- The stall's cause. The watcher that samples a stalled game is in
  `pass-1232/stallwatch.sh` and is not the runner's: item-sized, and no
  score names it.
- A blind second reading of 5510's arms: reader A's runs stand in for it
  on `lost_a_city`, and the thirty-eighth's takes reach the ways.
- The freeze (act 12).
