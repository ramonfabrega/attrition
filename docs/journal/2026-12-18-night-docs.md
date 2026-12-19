# night-docs: what every session pays to read, cut without losing a rule, 2026-12-18

A night row of the pass of 2026-12-18, second (`night-docs`, Fable 5.2,
branch `worktree-att-night-docs` off `6125ab724`), on Ramon's word that the
documents could be trimmed. It carries no item number and moves no score.
Its report, with the proposed `CLAUDE.md` diff, is
`~/Library/Caches/attrition/night-1223/night-docs.md`.

### What it found

Every driver read 169,372 bytes before its first brief: `CLAUDE.md` 25,984,
its opener 7,120, `docs/QUEUE.md` 41,438, `docs/TRACKS.md` 26,291 and
`docs/LOOP.md` 68,539. Most of what was not a rule in force was one of
three things.

- **A rule's teaching case, kept beside the rule.** About two bytes in five
  of `docs/LOOP.md`, and by its own preamble all of `docs/METHOD.md`.
- **A rule said twice.** Of the queue's lanes line's 41 clauses, 15 were
  already in `docs/LOOP.md` word for word or nearly, 12 are held by a tool
  or a guard that refuses, and 5 named a battery or a row that is closed.
  Four of `docs/METHOD.md`'s seven sections repeated `CLAUDE.md`.
- **State nobody had deleted.** The settlement paragraph of every side
  branch since 2026-11-24 (12,973 bytes of the queue), five passes'
  paragraphs in `docs/TRACKS.md`, and its table's state column, dated
  2026-11-14, which read "parity 0 of 1 games" under a headline of 264 of
  264.

One cause is the guard's own. `docs_guard`'s `QUEUE_SECTIONS` pins the
queue's sections in **lines**, so "The queue" could take no ninth line and
every ruling since 2026-11-14 was appended to one line, which reached 8,791
bytes. The pin held and the cost it was written to bound did not.

### What it did

| file | before | after | where the rest went |
|---|---|---|---|
| `docs/LOOP.md` | 68,539 | 48,932 | every section as it stood, whole, in `docs/audit/2026-11-09-loop-retired-clauses.md`, "Retired 2026-12-18" |
| `docs/QUEUE.md` | 41,438 | 18,786 | the lanes line and the maintenance notes in the same file, each under its own "Retired 2026-12-18" heading, the lanes line with a table of where each clause lives now; the settled branches and the handoff's standing block in `docs/audit/2026-12-18-queue-history.md` |
| `docs/TRACKS.md` | 26,291 | 11,778 | `docs/audit/2026-12-18-tracks-history.md` |
| `docs/METHOD.md` | 20,203 | 9,894 | `docs/audit/2026-12-18-method-as-it-stood.md` |
| `CLAUDE.md` | 25,984 | 25,984 | not this row's to edit; a diff to 23,761 is put to Ramon |

Nothing was deleted. Each audit file opens with what left with no live
successor and why. `docs/DECISIONS.md` is untouched.

`docs/LOOP.md` is the same six sections under the same headings, each act
of the pass under its number, and every phrase a tool cites in place. A
clause is now its rule, its tool and its decision's number. The gate's
five refusals are one list, the chain is seven numbered steps, and "The
lanes" has six named parts. Its preamble says which section is read when.
It took in eight rules that only the queue's lanes line had carried:
DECISIONS 175 §3 (a lane asks `away.sh`), 179 §5, 182 §7, 188 §4 and §5,
189 §1 and §4, 192 §4 and 193 §4.

### What a session reads now

| session | before | after |
|---|---|---|
| a commander, before its first brief (`CLAUDE.md`, its opener, the queue, the tracks, and of `docs/LOOP.md` what its preamble names) | 169,372 | 90,700 |
| a commander, by its first merge (`docs/LOOP.md` less the pass's section) | 169,372 | 101,111 |
| a pass (all of it) | 169,372 | 112,600 |
| a row's lane (`CLAUDE.md`, its brief, the handoff's dated line, `docs/METHOD.md`) | 69,310 | 56,749 |
| a client lane (`CLAUDE.md`, its brief, the dated line) | 42,521 | 40,269 |
| either lane, if it also reads `docs/TRACKS.md` as `CLAUDE.md` tells it | +26,291 | +11,778 |
| a subagent or a gate's reader (`CLAUDE.md`) | 25,984 | 25,984 |

**The aim was half for a commander, and this lands at 54 % before its
first brief and 60 % by its first merge.** What is left is not this row's:
`CLAUDE.md` (26 KB of the 91), the opener the pass writes (7 KB), and the
scoreboard lines a guard parses (6 KB).

### What held

`zsh tools/guard.sh the_handoff_s` exit 0 after every edit, and `python3
tools/queueledger.py` exit 0 (the numbers live in the queue fell 48 → 12,
each one that left already in a journal). The client's
`fidelity_inventory_matches_the_queue` and `the_play_list` pass.
`tools/brief.py` composes a brief for 5381 (`--kind residue`) and for 5379
(`--kind input`) before and after, and each pair differs in one line, the
base SHA: **no sentence left either brief**, because a brief pastes the
frame and the item and neither was touched. The script that cut the queue
asserts every scoreboard line, the opener, the six items and the preamble
byte for byte. One constant moved in code: `QUEUE_SECTIONS`' pin for "How
to maintain this file", 34 lines → 21, the direction the guard asks for.

### The second reading

Two Opus 5.5 readers, neither shown this row's reasoning, compared the
documents as they stood against what stands now and listed every rule in
force that was missing, weakened or new. Their reports are
`docs-review-loop.md` and `docs-review-rest.md` beside the row's report.

- **`docs/LOOP.md` and the queue's lanes line**: 4 lost, 9 weakened, 2
  invented, 2 doubted. All seventeen are mended in the commit after the
  cuts but one, which was the reader's miss ("sound is the loop's" stands
  in the queue's "Direct branch handoff"). Put back: the driver's note
  naming `seams.py --field` (DECISIONS 153 §9); a row's lane naming its own
  row's test (189 §2); `tools/prune_origin.py --lanes`; "or leaves it one
  line from whole"; whose a red on the corpus pins is; "never the pass's"
  and "never the mechanism"; what `handover.py to` refuses; the three
  things that reach the user, in the pass's own section; and that the
  count of games whole is never the number (151 §1), which this row had
  retired with the sample and which is a general rule. Corrected: "Fable's
  week stops at 90 %" is DECISIONS 134 §1, where this row had written 142
  §2. Removed: a sentence of this row's own in the preamble that no
  decision holds.
- **One the readers found that this row made, and could not settle**: the
  old text held "never all twelve" (148 §4) in one section and "every line
  kept" (173 §4) in another, and this row's first draft put both in one
  sentence. It now reads 173 §4 for a take that starts at its word and 148
  §4 for a take from frame 0, which is 173 §4's own reason. Item 10 below.
- **`docs/METHOD.md`, `docs/TRACKS.md` and the rest of the queue**: 1 lost,
  1 weakened, 1 wrong, all mended. Put back: a claim that needs a
  behavioural check is written into the open questions with the check
  named; a worker parks what names the headline's frame and the commander
  books it at the merge. Corrected: the list of files that hold the
  renderer's constants, which named six of twelve and one that holds none.
  The table's first four columns, every scoreboard line and the six items
  were confirmed byte for byte, and each of the eleven new state cells was
  judged fair against the newest pass's paragraph.

The two readers cost 277,316 tokens between them and eight minutes.

### For the pass

Left where they stood, because each needs a ruling:

1. **The roster's chain bullet** in `docs/LOOP.md` ("This is the pilot").
   The milestone closed on 2026-11-18 (DECISIONS 143 §1) and "The workers"
   in `docs/TRACKS.md` names five seats and no chain builder.
2. **"Fable's week stops at 90 %"** (DECISIONS 142 §2). This row's own
   brief said 95 %, and the pass of 2026-12-17, fifth, stopped at 99 %.
3. **"`gate_run.sh` refuses a scoped gate, exit 93, past twenty and the
   four seats"**: the seats are five since DECISIONS 196 §2.
4. **The wake by `CronCreate` at 06:07**: `tools/driver_watch.py` and
   Ramon's word of 2026-12-07 against a wake into a deep context may have
   superseded it.
5. **`docs/LOOP.md`'s "Ratification, and the passes" in a file of its own**
   (11,247 bytes no commander needs). Its acts are cited by number from
   seven tools and three documents, and the move changes `CLAUDE.md`'s
   table of which file holds what, so it is Ramon's. Until then the
   preamble asks a commander not to read it.
6. **A byte pin on the queue's sections** beside the line pin, so the next
   long line is refused.
7. **`Recording:` (2,240 bytes) and `Hud:` (625) in the closed form** the
   other scoreboard lines took on 2026-11-14, with their guards.
8. **The state column of `docs/TRACKS.md`'s table** now names scoreboard
   lines and four words of state a track (whole, closed, open, no seat),
   taken from the newest pass's paragraph. The pass maintains that page:
   if a cell is wrong it is this row's error.
9. **`CLAUDE.md` says of `docs/METHOD.md` "each with the case that taught
   it".** The cases are one hop further now, in the audit file its
   preamble names.
10. **A ranges take's lines.** `docs/LOOP.md`, "Takes", scopes DECISIONS
   148 §4 ("never all twelve") to a take from frame 0 and gives a take from
   its word every line to 12,000 (173 §4). That is this row's reading of
   two clauses the old file held apart, not a ruling.

### What is not established

Whether a commander obeys a preamble that tells it which sections to read:
the next tranche's first gate log carries its `Driver:` depth, and
`gate-pass-1223.log`'s is the figure to set it beside. Whether any rule a
driver needs was lost in shortening `docs/LOOP.md`: the two readers
found twenty and the old sections are whole in the retired file, so the
first clause a driver cannot follow without its case is the one to put
back.
