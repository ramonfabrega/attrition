# The queue ledger — where the deleted numbers went

`docs/QUEUE.md` deletes a finished item rather than striking it, and the
deletion is a **claim**: the work landed, and its story is in
`docs/JOURNAL.md` under that number. `tools/queueledger.py` checks the
claim on every run of `tools/guard.sh`. This file is the escape hatch for
the numbers the check cannot see — an item retired in a phrasing the
journal never used, one dropped on purpose, or one that turns out to have
been lost.

**A line here is not a pardon.** It says what happened to the number, with
enough evidence that the next reader does not have to re-derive it. The
default disposition for a number nobody can account for is not `dropped`;
it is re-booking the item in the queue.

## Why this exists

On 2026-09-06 the post-crash rewrite that landed item 227 — commit
`8b37e5f`, whose own message reads *"Recovered from the worktree the crash
left behind"* — shed 196 lines of queue, and five consecutive items went
with it. That run of five is the only one of its kind in the file's
history; every other retirement in 218 numbers was one or two at a time.
Two of the five had in fact landed. **Three had not**, and nobody noticed
for a day, because every check anyone ran was a *branch* check and the loss
was one level below it: `loop-234`'s branch tip was a docs-only handoff
commit that merged clean while the item's actual product — 406 lines of
`crates/sim/src/units/anim.rs` — sat uncommitted in the worktree, scheduled for
reaping. `git worktree remove` refusing a dirty tree is the only reason it
survived (2026-09-07; the recovered work is on branch `rescue-234`, commit
`0e14e48`).

## The crash cluster, audited 2026-09-07

- **230** landed — `unit_masks & 8` is compared in
  `crates/rondata/src/diff/unit.rs`, and its note says the disagreement it
  was booked for ("335 of these 450 unit-frames") is now zero:
  *"At zero it is an ordinary row of the labelled comparison, and that is
  what it is now."* The cause was `clear_partial_path`, not the refused
  step the row named (`docs/MOVEMENT.md`, "The verified line's lifecycle").
- **231** landed — `Sim::same_group_soft` in `crates/sim/src/movement/collide.rs`
  carries the three-rule split whole, including the correction that
  `(iVar7 == 0 || iVar7 == 0xc)` short-circuits the action test for the
  other seven kinds, and the two seams (`+0x104`, `CHANGE_FORM`) are named
  in place.
- **232** re-booked — `Levels::for_player` in
  `crates/sim/src/economy/holdings.rs` still returns `Levels::BASE` and ignores its
  player. Re-booked in the queue under its own number.
- **233** re-booked — `Sim::process_building` in
  `crates/sim/src/cities/city.rs` still keys the 32-frame phase on
  `frame + b as i64`, the `Vec` index, where `Build::process@0061edf0:728`
  keys it on the object number. Wrong the first time a slot is reused.
  Re-booked.
- **234** re-booked — recovered from the reaped worktree onto branch
  `rescue-234`. Re-booked.

## Retired before this ledger existed — unverified

These nine left the queue between 2026-08 and 2026-09-06 without a journal
entry naming them, and their disposition has **not** been audited. They are
listed so the guard has a truthful baseline, not because they are believed
finished. Auditing them is part of the re-booked item that introduced this
file; each one is a ten-minute read of the code the row names.

- **96** unverified — retired 2026-08-27 era.
- **108** unverified.
- **118** unverified — booked with 119 in the same commit.
- **119** unverified — booked with 118 in the same commit.
- **162** unverified — the journal's 2026-09-02 entry touches the same
  ground ("the fifty was a goody box") without naming the number.
- **192** unverified — the merchant's unpack window may have closed it
  (journal, 2026-09-06) without naming it.
- **199** unverified — `1/19` turns wrong on the same frame as 198: right
  speed, wrong heading, +14,−20 against +25,0.
- **200** unverified — `1/2015`'s `y_internal` four cells south from 4577,
  15936 against 15744, four hundred frames downstream of the parting.
- **214** unverified.

## Item 7, and the parser that hid it, 2026-09-07 / 2026-09-17

- **7** landed — Orders, `docs/ORDERS.md` and `crates/sim/src/orders.rs`,
  struck through in the queue as done on 2026-08-21 (`57546c07`) and never
  named `item 7` in the journal because the entry predates the phrasing.
- The 09-07 row here said 7 "was never booked", and that was wrong:
  `queueledger.py` then read item references with
  `re.findall(r"\(([\d/,\s]+)\)", …)` and pulled every `\d{1,3}` out of the
  group, so item 253's **coordinate** `(11,7)` registered 7 and 11 as live
  numbers and the real item 7 was hidden behind the false one. Item 279
  booked the fix; the third Fable pass (2026-09-17) landed it — `(N)` and
  `(N/M)` only, and `item N` case-insensitive — and the guard's first run
  with the fix named the real 7 above. Both false alarms were made to
  fail on purpose first (`docs/audit/2026-09-17-fable-pass-3.md`).

## Referenced and never booked — the phantom check, 2026-09-17

- **304** and **224** were each written into an item as a dependency
  ("wire when 304 closes"; "takes 224", since 2026-09-04) and never booked
  in any form. The ledger now fails on a number the queue *refers to* that
  no revision ever booked; both were booked the day the check landed.

## Closed by another item's landing, 2026-09-24

- **694** landed with item 706 — East Indies' 15782 was who=1's birth of
  `1/60`, The Senator, which the Senate's patriot arm now trains
  (`docs/TECH.md`, "The government patriot"). Its value diff is
  `run78_s_old_word_keeps_its_value_diff`
  (`docs/journal/2026-09-24-item-706.md`).

## Closed by another item's landing, 2026-09-26

- **831** landed with item 870: `Unit::do_non_flat_gather@005f0170`'s
  every-call `group` −1 write (`5f0237`/`5f023e`), measured by 824 and
  queued for the AI lane, was the writer of `1/11`'s `group` on East
  Indies block 8369 (run98), and 870 built it on that chain. Its twelve
  floors are among 870's re-pins (`docs/GROUPS.md` §29,
  `docs/journal/2026-09-26-item-870.md`).

## Re-booked under another number, 2026-10-07

- **1631** dropped, re-booked as 1639: Great Sahara's coverage word at
  frame 2323, booked by the
  commander in the drain (`b1d12c5e`). The twenty-seventh pass, with
  Ramon, re-booked the same word as **1639**, the re-race: three racers
  on one brief, one session a landing, the roster decided on its score
  (`docs/DECISIONS.md` entry 64, amended). Nothing landed under 1631.
- **3576** dropped by the fifty-fourth pass, unbooked: the Greek Classical
  twin at `cover=1`, owed by the pair's close under DECISIONS 92 §2. Three
  twins in a row (3552, 3572, 3573) entered no function another lockstep
  trace had not, so a pair that varies only age and nation books no twin
  (DECISIONS 93 §2). Nothing landed under 3576.
- **3582** dropped by the fifty-fourth pass, unbooked: the Korean Ancient
  twin at `cover=1`, as 3576 (DECISIONS 93 §2). Nothing landed under 3582.
- **3583** dropped by the fifty-fourth pass, unbooked: the Chinese Medieval
  twin at `cover=1`, as 3576 (DECISIONS 93 §2). Nothing landed under 3583.
- **3689** dropped by the fifty-ninth tranche's commander, unbooked: the
  Roman Gunpowder word on 2926, held behind 3688 for the same Heavy
  Knight blow. 3688's fix (the Monarch's cavalry bonus in
  `UnitData::attack`) closed it whole, 2926 → 4062 of 4062
  (`docs/journal/2026-10-26-item-3688.md`). Nothing landed under 3689.
- **4043** closed at the seventy-sixth pass, unbuilt: `shape.py` printing every file over a
  target's ceiling. The structure track is done and no structure booking will cite `largest`
  again; the row's text is in `docs/audit/2026-11-09-fable-pass-76-closed-rows.md`.
- **4045** closed at the seventy-sixth pass, unbuilt: a `start` kind for `tools/brief.py`. The
  start track is the driver's own from this pass, built by in-session builders whose brief
  is not the frame, and the driver gates at the merge (DECISIONS 116).
- **3997** closed at the seventy-sixth pass: the rule it asked for is in the chain (the push
  reads the gate log's own `gate exit 0`) and in the driver's definition of banked; no
  drain pushed red in four tranches.
- **3821** closed at the seventy-sixth pass, superseded: there is no second row for a drain to
  arm. The driver clears itself and reads `--status` before the arm (`docs/LOOP.md`, "The
  driver").
- **3382** closed at the seventy-sixth pass, folded into Loop 4042, the whole gate's length
  with an owner: one slow test a pass was never taken in twenty passes.
- **3350** and **3237** closed at the seventy-sixth pass, folded into item 4039, the census
  filler: both are definitions of what the census counts, and 4039 lands the readers' marks.
- **3188** closed at the seventy-sixth pass: the nations lane it spoke for has not run since
  the fifty-fourth, and the rules track is whole.
- **3143** closed at the seventy-sixth pass: host admission stays (DECISIONS 75, 76) and its
  receipts are on every gate; the slot policy and the reaper were Ramon's and are not asked.
- **3118** closed at the seventy-sixth pass: no pass can hear the box. The muted-launch trial
  is Ramon's whenever the sound bothers him.
- **4040**, **4041** and **4044** built at the seventy-sixth pass by one Opus 5.5 builder, each red
  first (`docs/audit/2026-11-09-guard-of-guards.md`): the reflex runs a filter on both crates
  and names one that matches nothing; thirteen walks hold a floor on what they read; the
  sweep's readers take its files off the module tree.
- **4049** built at the seventy-sixth pass by an Opus 5.5 builder, red first on the farm's old
  shape: a type counts in register only on records some side draws. K re-pinned 59 → 55 on
  four building types no side draws; item 4061 is the scaffold that brings them back.
- **4503** dropped at the pass of 2026-11-21, second, unbuilt past its first act (DECISIONS 149 §2). It
  was the sample's draw word from 5273, act two. Item 4501 took the first act and item 4521 moved
  the word 5273 → 5460 on computer 1's defeat, so the frame its next act names is behind the score.
  The word's next parting, 5460, is on the take item 4526 makes.
- **4617** dropped at the merge of item 4770, 2026-11-27, unbuilt: its row came whole on another
  item's rule. It was the seventh's row 8 from units 9896. Item 4770 made `Unit::fight`'s packer arm
  `find_new_target` whole, for row 83's Artillery on 4624, and on 9896 run1851's units record 50 took
  `orders.count` 1 -> 3 as theirs; row 8 agrees on all twelve lines for 12,001 of 12,001 states
  (`~/ron-data/lane-4770/held-out-scores-7fcbdf279.log`, the merged tree), the headline 52 -> 53.
- **5110** dropped at the merge of item 5109, 2026-12-08, unbuilt: its row came whole on another
  item's rule. It was the eighteenth's row 32 from units 3670. Item 5109 made `Ammo::check_hit` never
  find the round's own shooter (`00678d90`), which was row 72's leaf on 5254 and row 32's on 3670;
  row 32 agrees on all twelve lines for 4,680 of 4,680 states on the merged tree (the eighteenth's
  line 1 -> 2 of 8, `gate-tranche-1208b`'s rerun), the headline 144 -> 146 of 152.
- **5182** dropped at the drain of 2026-12-10, unbuilt: its row came whole on another item's rule. It
  was the twentieth's row 110 from leaders 5080, pinned by item 5145 on its own base. On the merged
  tree (items 5171 to 5177 in) row 110 agrees on all twelve lines for 24,001 of 24,001 states
  (`rescore2`, the drain's re-score; re-pinned in `held_twentieth.rs`). ~~The rule is not bisected, and
  the solve's shape (three leaders' `who..ally_mask` 0 -> 87) is the one item 5171's region order
  mended on the nineteenth's row 0.~~ The rule is item 5168's wonder ramp, merged before 5171: the
  pass of 2026-12-10, second, scored the row at six trunk commits, and item 5145 had pinned on
  `cb98fe16d`, three bookings older than the drain read (DECISIONS 182 §3). The twentieth's lines
  52 -> 63 of 96.
- **5236** dropped at the booking of item 5234, 2026-12-13, unbuilt: row 133's fog-plane leaf named
  5234's fields and took its seat (DECISIONS 152 §2); 5234's one build moved both rows (RECGAME §113), and
  row 133's next word is 5239, from 16772.
