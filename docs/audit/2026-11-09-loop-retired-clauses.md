# The loop's retired clauses, as they stood on 2026-11-09

Moved whole from `docs/LOOP.md` by the seventy-sixth pass (`docs/DECISIONS.md`
entry 116), which made one driver of the commander and the steer. Nothing
here is live: the live rule for each is in `docs/LOOP.md`, "The driver".
Kept because a clause carries the case that taught it, and the next change
to the roster, the lane count or the handover should read what was tried.

## The roster, and who spawns whom (retired)


**Fan-out rules.** **Opus drives.** It is the default for a subagent and for
the session, and it carries this work end to end — implementation, diffs,
widenings, readings, adjudication under the marker discipline, the
documents and the queue. **Fable never reads blind and is never a
subagent.** It is the **steering session** — every twenty items, or sooner
when the headline has not moved for two sessions running — in the main
thread: is the tranche real, has the headline moved, what is the finish
line; then the batched ratification of the *marked rows only*,
any verdict that overturns an earlier one, a listing read where the
decompiler is wrong, the rewrites of this file and the queue, and **the
loop's own items** — tooling, guards, the queue's rules — which live in
`docs/PARKED.md`'s Loop section and are never spawned to a worker; **a
Loop item that two tranches running did not reach closes at the pass**,
its text kept in the pass's record, and its next reach files it again
(`docs/DECISIONS.md` entry 54). It writes the next opener and **spawns the
commander, and nothing else** — never a worker: one pass did, on an
opener that said "refill", and ratified a trial only the user decides
(DECISIONS 59, 61). Never Sonnet on a reading or an adjudication;
**the workers' roster is the user's, set at a steer** (DECISIONS 61):
**four lanes from the forty-sixth tranche: Opus 5.5 at `--effort
medium` on each of the two battery words' lanes, landing wide, and
Sonnet 5.5 at `--effort medium` on each of two sweep lanes** (Ramon, at
the forty-fifth steer, DECISIONS 84: the second sweep is the
token-for-CPU trade, its clock its own subagents' and no capture lane
held; three lanes stood from the forty-fourth steer, DECISIONS 83, four
from the fortieth, DECISIONS 78–82; `ccc spawn --name lane-<N> --worktree=att-<N> --model 'claude-opus-5-5[1m]' --effort medium` and
`--model 'claude-sonnet-5-5[1m]' --effort medium` — **`--worktree=att-<N>` on every spawn**: without it a
lane from the integration row runs in the integration checkout (Loop 3837: 3835's first spawn, stopped within the
minute; the sixty-fifth pass) — after three Opus
tranches measured against three Sonnet ones, DECISIONS 65 and 68; the
model and effort verified from each worker's transcript and the spawn
line — the harness's defaults differ by model, and a trial once moved
two settings for one).
**Two kill rules ride with a medium lane**: a booking gate red on its merge for what its
own lane gate passed returns that lane to Opus 5.5 at high — **a red
on a pin another landing's merge
moved is a re-pin, not a trip** (parked 1469; seven of twenty merges
moved one in the twenty-fifth tranche, Opus lanes among them) — and a
lane that lands nothing in three
attempts on one word gets an Opus successor on that word. **No pass
and no commander changes the roster**: a pass scores it lane by lane
and recommends, and the user decides at a steer. The model is said in
user-visible text each time. **A commit's trailer names the model the worker's own system prompt
names** — never one the brief dictates, and never the harness's attribution
reminder alone, which has been wrong. A commander may land a **one-clause safety fix in this file itself**
when its evidence is measured and its source named, filing a `FABLE:` row
the same day; everything else in this file waits for the pass.

## The lanes (retired: the lane rule's history, and the commander's count and clear)


**Two lanes, on Ramon's word (DECISIONS 114 §3); the count moves only
when a pass names the bottleneck a third lane would relieve.** The clause
below — add a lane while waiting holds, take it away when it does not — is
history from the seventy-fourth pass: it flipped the lane five times in
eight tranches without naming what it waited on; Loop 3996 named it (28
of 34 waiting minutes a session are the tests running), so the lever is
the gate's length. A pass reports the shape and recommends under "For
Ramon"; it does not move the count.

**Lanes are independent.** Lanes are throughput, not a pair — **one to
an open word, and the queue's handoff says how many**: each lands, is
chained and is refilled without reference to another's state, and the
only coupling between them is the merge and what the brief reserves.
**A pass adds one lane a tranche while a landing's waiting holds** —
`tools/tranche.py`'s waiting minutes a landing no more than a fifth
above the tranche before — **and takes one away when it does not** (the
fifty-fourth pass, DECISIONS 93: a third Opus lane raised waiting 34.3 →
58.8 a landing and the gate 26.1 → 41.0 a session in the same 9 h 55 two
lanes had taken, so the fifty-fifth runs two) — **and a lane the rule
took away is not re-added while the gate class that took it stands**
(the fifty-fifth pass, DECISIONS 94 §1: two lanes waited 40.5 a
landing against the fifty-fourth's 58.8, which the letter reads as
"holds, add one", but the third lane's cost was the gate on a
sixteen-core host, 26.1 → 41.0 a session, and the gate on two lanes
read 30.7 this tranche, above the 26.1 it was taken at; the lane
returns when a two-lane tranche's gate a session is under that figure,
or the gate's class is cut — the lever Loop 3608 pulls; **the fifty-sixth
pass measured that lever at zero**: the gate read 34.2 a session and
every stand-up's lane gate still ran the timed suite, because a stand-up
also adds the coverage driver's window line and two test-kit rows, which
the rule did not read — it reads them now, eight of that tranche's
twenty gates would have kept the fast suite, and the fifty-seventh's
drain measured it: **the rule fired on every stand-up and saved
nothing** — each gate's `gate-policy.json` reads 758 timed tests left
and the journals 16–19 release minutes — because the budget's file
times the data crate alone and the sim crate's five test binaries ran
whole, 680 of a stand-up's 1,044 release seconds in the pass's replay
of 3626's gate; **the fifty-seventh pass cut them** (Loop 3653,
`sim_crate_left`): a lane that touches no path under `crates/sim/`
leaves the sim crate to the booking gate, which runs it on every
merge — **measured at the fifty-eighth's drain**: seven of nine
stand-ups ran release 5.6–6.9 against 17.3–23.8 for the rest, and the
two that widened on one data-crate file each (3629, 3665) ran 18.0
and 18.3 because the cut was tied to the fast suite, so the
fifty-eighth pass reads it on the branch's paths alone, widened or
not (Loop 3676: the sim crate depends on nothing in the workspace);
**and the gate read 25.3 a session on two lanes, under the 26.1 the
third lane was taken at, with waiting 40.2 a landing against 46.5 —
so the third lane returns by this clause for the fifty-ninth**, three
Opus lanes at medium, read at its drain against 40.2 waiting and 25.3
gate, and a fifth above 40.2 takes it away again (DECISIONS 97); **the
fifty-ninth's drain read 57.3 and the lane goes again** (DECISIONS 98
§2) — and its cost was not the door: admission 2,834 s against the
fifty-fourth's 4,305 and two gate ends of thirteen past the cores, but
the residue lanes gated three to five times each on `Base moved:`,
every landing touching the rubric pin, the AI section, the test-kit
rows and the window line, 908 of 1,145 waiting minutes on the gate
class (Loop 3694); **so the lane returns when Loop 3694's lever is
built and measured on a two-lane tranche — a base move on row-list
paths alone no longer re-runs the lane gate — or on Ramon's word,
never on a two-lane gate figure alone, which 25.3 already was**; **the
sixtieth measured two lanes without the lever** — waiting 37.4 a
landing, the gate 26.3 a session, the door 1,096 s, and fifteen lane
gates past the first with every quoted overlap a row list — **and the
sixtieth pass built it** (`release_gate.py`'s `row_list_overlap`,
DECISIONS 99 §2) **and the sixty-first measured it** (DECISIONS 101
§1): nine lane gates past a lane's first against fifteen, five base
moves on row lists alone landed on their verdict with no re-gate, the
gate class 26.9 a session against 26.3 — **and waiting read 44.6 a
landing against 40.2, so the lane does not return for the
sixty-second**: the rise was the capture class, 3.2 → 9.8 a session on
five packets and run1419's two stalls, not the gate's, and a third
lane contends for both; the lane returns when a two-lane tranche reads
waiting under 40.2 and the gate class under 26.1 — the figure it was
taken at — or on Ramon's word; **the sixty-second read 42.3 waiting and
26.8 gate a session on two lanes** (DECISIONS 102 §1; the drain's handoff
had read 40.6 and 25.3 off an index that missed the last session's gate
wait), both over, **so two lanes for the sixty-third** — and where the
sixty-first's rise was the capture class, this one's is not: the capture
class fell 9.8 → 4.5 and the gate class held, because thirteen residue
items gated at 19.5–23.1 release minutes against the seven stand-ups'
7.8–9.3, the sim crate's own suite under `sim_crate_left`, which no lane
rule moves and Loop 3777 measures); **the sixty-third read 42.0 waiting
and 26.2 gate a session on two lanes** (DECISIONS 103 §1), both over by a
hair, **so two lanes for the sixty-fourth** — with no lane gate run twice
(six the tranche before) and the capture class at 2.4, the class is the
residue items' single gates, 20.4–23.5 release minutes against the
stand-ups' 8.3–9.8 — **and Loop 3777 measured those minutes as 273
emulator sweeps re-run past the cache cap on every gate, and the pass
built the compressed cache** (DECISIONS 103 §1): the five binaries 683.5
→ 41.8 s warm, so the sixty-fourth's gates run without them and its
drain reads the rule) — **and the sixty-fourth read 26.3 waiting and 15.3
gate a session on two lanes** (DECISIONS 104 §1), both under the figures
the lane was taken at and not by a hair: the residue lane gates 9.9–12.2
release minutes against 20.4–23.5, the stand-ups' 9.2–12.1, **so the
third lane returns for the sixty-fifth**, three Opus lanes at medium, read
at its drain against 26.3 waiting — a fifth above, 31.6, takes it away
again — and 15.3 gate, and watched on what the lane cost before: the door
(1,320.5 s on two lanes) and the lane gates past a lane's first (three
this tranche, none on a row list: 3804 on a moved base, 3810 twice, 3811
on an empty filter, Loop 3818)) — **and the sixty-fifth read 43.0 waiting
and 21.3 gate a session on three lanes** (DECISIONS 105 §1), 43.0 against
the 31.6 a fifth above 26.3 allows, **so the rule's letter takes the third
lane away for the sixty-sixth**, two Opus lanes at medium. What it cost
was the door and the chains, not the lane gates: admission 6,234.8 s
summed against 1,320.5, seven gate ends of fifteen past the cores against
one, the whole booking gates 50.4–53.2 release minutes against 44.1–49.4,
two merges of the two map chains conflicting in `floors.rs` (3825, 3828;
`message` 0.8 → 6.4 a session) and one lane 96 minutes on a hung mutant
(3831, Loop 3839) — while the landing read 6.21 USD against 8.82 and the
twenty took 9 h 04 against 11 h 39. The lane returns when a two-lane
tranche reads waiting under 26.3 and the gate under 15.3, the two-lane
figures it was returned on, or on Ramon's word, which the landing's price
and the tranche's clock argue for (DECISIONS 105 §1) — **and the
sixty-sixth read 25.0 waiting and 12.3 gate a session on two lanes**
(DECISIONS 106 §1), both under, **so the third lane returns for the
sixty-seventh**, three Opus lanes at medium, read at its drain against
26.3 waiting — a fifth above, 31.6, takes it away — and 15.3 gate, and
watched on the door (1,669.2 s on two lanes against 6,234.8 on the last
three) and on the whole gates' length (46.3–48.8 release minutes) —
**and the sixty-seventh read 27.3 waiting and 13.3 gate a session on
three lanes** (DECISIONS 107 §1): over the 26.3 it was returned on, under
the 31.6 that takes it away, and 21.4 without one lane's 93-minute
unguarded `multiprocessing` respawn (3886), the gate under 15.3, **so
three lanes stand for the sixty-eighth**, read at its drain against the
same two lines; the door 2,982.5 s and the whole gates 45.1–54.7 —
**and the sixty-eighth read 18.9 waiting and 7.5 gate a session on
three lanes** (DECISIONS 108 §1; the drain's "14.1 a gate" was the
booking gates' mean length, never the rule's figure, which is
`tranche.py`'s gate class a session), both under, **so three lanes
stand for the sixty-ninth**, read at its drain against the same two
lines, the door 540.0 s and the whole gates 48.5–51.1; **a tranche that
drains for want of items is read at its count** — thirteen, two slots
idle from landing 10 — and its supply is the pass's to fill, never the
rule's to answer: the implicit residue (108 §2) is the pool — **and the
sixty-ninth read 42.1 waiting and 15.2 gate a session on three lanes**
(DECISIONS 109 §1; the drain's 42.8 and 15.1 were read on 24 sessions,
the pass's on 25): the gate under 15.3, the waiting past the 31.6 that
takes the lane, **so the rule's letter takes the third lane away for the
seventieth**, two Opus lanes at medium. What it cost was the chains, not
the door: eight merges backed out on row-list conflicts (3909 with
3910, 3915 with 3916, 3920 with 3923 and once more, 3924) and re-landed,
each a lane gate of 12–46 minutes and a message wait — three chapter
lanes landing on the same four row lists conflict pairwise, a
three-lane cost by construction — and one clear held forty minutes by
its own `blocked` row (Loop 3931, built); admission 3,419.3 s and the
whole gates 46.3–52.6 held. The lane returns when a two-lane tranche
reads waiting under 26.3 and the gate under 15.3, or on Ramon's word;
the seventieth's supply is three items and what they park (109 §2), so
the third lane's absence costs one wave — **and the seventieth read
26.1 waiting and 10.6 gate a session on two lanes** (DECISIONS 110 §2;
seven landings, drained on supply): both under, **so the letter returns
the third lane, and the count follows the supply** — three Opus lanes
when the next tranche's first wave is three items or more, two
otherwise, and the supply is Ramon's, never the rule's to answer —
**and the seventy-first read 52.0 waiting and 21.0 gate a session on
three lanes** (DECISIONS 112 §1; thirteen landings, drained on supply):
the waiting past the 31.6 that takes the lane and the gate past 15.3,
**so the rule's letter takes the third lane away for the
seventy-second**, two Opus lanes at medium. What it cost was the chains
again, by construction: ten chain takes of one track landing in the
same two files (`floors.rs`'s `MapgenStyle` rows and
`rondata/src/mapgen.rs`'s arms) — 3950's merge backed out once and
3951's three times, each a `ccc update --keep-conflicts`, a lane gate
and a message wait (3951: 114.0 minutes waiting, 44.3 gate, 31.1
suite, 31.7 message) — and the row-list lever could not spare them,
since every one of those conflicts also touched code (`mapgen.rs`,
`map_lakes.rs`, `sim/src/lib.rs`), so no row-list regex is added; the
door 5,594.7 s and eight gate ends of twelve past the cores, the whole
gates 45.9–64.4 release minutes. The lane returns when a two-lane
tranche reads waiting under 26.3 and the gate under 15.3, or on
Ramon's word — **and the seventy-second read 54.9 waiting and 21.8
gate a session on two lanes** (DECISIONS 113 §1; fifteen landings,
drained on supply): both over, **so two lanes stand for the
seventy-third**. What it cost was the instrument track by
construction: nine of thirteen lane gates widened — every coverage item
moves a pin — and ran 31–53 release minutes (3963 52.9, 3964 49.6,
3970 39.3, 3971 38.0), the `other` class 11.9 a session that
`tranche.py` cannot name (3965 82.7; Loop 3996), one capture class of
65.5 (3961), the door 6,386.2 s and eight gate ends of fifteen past the
cores; the seventy-third's AI track is seven items that each move a pin
too, so its gate class is read for what the shape costs, not the lane
count. The lane returns on the same two lines or on Ramon's word; a
lane with no word of its own is a sweep lane, which runs the
original's functions under the emulator and contends for no capture
(DECISIONS 61) — **and with no battery word open and the sweep pool
spent, an Opus lane takes a `reading` or a `coverage` item** (entries 84
and 87; never Sonnet) **and a Sonnet lane the sweep rows the pass names, or stands
empty** (the forty-seventh pass, DECISIONS 86: the held-out battery ran
eight of eight whole, every battery word closed, the `port` and `name`
marks drained). **The commander counts landings since the last steering pass — by
`git log` from that pass's commit, never from its own last clear — and
stops at twenty**, writing the handoff and saying the steering pass is
due — **its `For the pass` counts are the tables'**: `tools/gates.py <tmp>
--since <the last pass's gate log>`'s last two lines and `tools/tranche.py
--base <base>`'s last, pasted, never a count from memory (Loop 3564: one
drain said "no red booking gate" over two, the next "one `DEEP`" over
three), **after `lore index`** (the sixty-second's drain read 40.6
waiting and 25.3 gate off an index that missed the last session's gate
wait; the pass read 42.3 and 26.8, DECISIONS 102 §1) — **or sooner, on the user's word, as a pit stop** (Loop 3439, entry
88: the forty-ninth drained at sixteen): **a capture that is running is
never stopped halfway** — a reprioritisation stops *future* captures
only, because a game cut short spends its run number and its lane for
nothing — **and a question that wants a cold look waits for the pass or
calls it early**, never a worker's mid-item redirect; **and a finding it would raise at that pass is filed in
`docs/PARKED.md`'s Loop section in the turn it is noticed**, the
handoff's `Fable backlog:` count moving with it — a finding narrated in
chat has told nobody (parked 509), **and a journal's own "for the Loop"
line is filed at its merge**: four journals of one tranche named the
same broken waiter and the pass found it in the table (656's sequel);
**the commander clears at the seam after every tenth landing** (`ccc
clear <own ref> --then continue`), the handoff written first, never in
the middle of a chain — a clear left free was not taken in three
tranches (`docs/DECISIONS.md` entry 55) — **and the arm is the turn's
last act, and the turn ends**: it fires only on an idle row, and a
commander that armed it and went on to merge the next landing
cancelled its own clear three times in one tranche and ran to 402 k
(parked 1314). **A landing that re-invokes the commander under an
armed clear is merged and the turn ends without cancelling**: the arm
stays through that turn and fires at its end; `ccc clear <ref>
--status` is the only question asked of it — never `--cancel`, and
`--status` reads "not armed" for some seconds while a fire is in
flight, which is not "dropped" (parked 1392; ccc 0.1.38). A landing
that arrives while the clear fires reaches the cleared session as the
turn after its prompt, measured. A second lane may run a
parked value-diff row *beside* the word's frame, never instead of it — a
rule about what it works on, never about when it is spawned.
`docs/DECISIONS.md` entries 40 and 45.

## The handover between the commander and the pass (retired)

**The commander and the pass spawn each other, and neither waits on a
person** (`docs/DECISIONS.md` entry 61). Each is a session of its own in
the integration worktree, started fresh: the pass ends by clearing the
commander's row into the next tranche — `ccc clear commander --then
"<the queue's opener>"`, armed with the tree committed — and the
commander, at twenty landings, with its handoff written, its gate green
and its lanes drained, ends by clearing the pass's row the same way:
`ccc clear steer --then "<the opener>"`. **That clear is the drain's last
act and the only one; a drain that stops without it is a stall** (Loop
3536: the fifty-second tranche's commander halted at twenty reading
"never message the steer row" as "never clear it", and the handoff waited
36 minutes for a person). **The steer's row is idle when the drain arms,
so the fire is immediate, and the drain reads it**: a backgrounded `sleep
150; ccc clear steer --status` is armed after the clear and the turn ends;
when it re-invokes the session, a `did not fire` — a person's unsent draft
in the steer's prompt box, which ccc never submits or deletes — goes to the
phone as a permission-shaped block, with the opener in the message (Loop
3821: the sixty-fourth's arm was refused that way and the pass began eight
hours late, on Ramon's question). The opener the pass writes names the verb. **The two rows are permanent
and `spawn --replace` is not used**: a cross-session clear fires (ccc
measured it, 2026-10-07, `docs/DECISIONS.md` entry 64 (iv)) when the
target's tree is committed at the arm and at the fire, the target is at
`tempo=idle`, and ccc.app or a headless attach is serving; the session
uuid changes and the name, model and bridge id stay. A stray row is
dropped with `ccc forget <ref>` (ccc 0.1.39), which keeps the worktree
and branch and refuses a row that still has a process (`ccc stop`
first) or a tree the harness or ccc cut — those are `ccc rm`'s (parked
1541: four stale rows stood for a day and the twenty-seventh pass
removed them). One of the two is
live at a time and only the live one edits the worktree; the `attrition`
row is the user's, where a steer with the user happens, and it edits
nothing there while a commander's lanes are out. **The two rows hand over by `ccc clear <row> --then
"<opener>"` and by nothing else; a clear is not a message.** Lanes
message the commander, as they must; **nobody messages the steer row**,
and the steer messages nobody — its product is the committed tree and
the opener it arms, and a decision taken with Ramon while a commander
runs is Ramon's to send or waits for the next pass (Loop 3499: the one
time it happened, a relayed decision came back hours later as a status
line that re-read a 300 k-token context; Loop 3536: "never message" was
once read as "never clear", and a drain stopped).

## Retired 2026-11-14: the chain's waiter block

The pass of 2026-11-14 (`docs/audit/2026-11-14-docs-compaction.md`, R5)
replaced this block of `docs/LOOP.md`, "The chain", with a pointer to
`tools/lanewait.py`'s header and the three rules the tool cannot hold: an
exit is answered in its turn; a done line that arrives while a wait runs
stops the wait and re-arms it without that lane; no message is sent to a
lane beside an armed clear. It ruled Loop 4051 and 4055 closed: the header
is the authority, whatever still fires. Every exit and line the block names
(`LANDED`, `ENDED`, `HELD`, `QUIET`, `DEEP`, `STALLED`, `UNCLEARED`,
`WAITING`, `PUSHED`, `DRAFT`, `ARMED`, `ARM-REFUSED`, `GATING`) is in the
header with its answer, read one by one on the tree at `e8b6a8359`. Two
things the block says and the header does not: **the commander's `DEEP`
answer may be "land" when the item is finished** (Loop 3833; the header's
`DEEP` paragraph gives the draft answer only, and its Loop 3833 paragraph
is the waiter's side of the same case), and **a `Left to do` heading is a
draft's word as `draft` is** (Loop 3925), which the tool holds in its code
(the comment above its draft reader) and not in its header. The block as
it stood, verbatim:

**And a spawn is followed by a wait on the lanes** —
`python3 tools/lanewait.py <every live lane>`, backgrounded, re-armed
at its every exit: it exits on a push to a lane's branch, on a row
that left `working` and stayed out, and on a hundred quiet minutes.
Three lanes of one tranche wrote their landing in their own transcript
with the message tool never loaded, and the commander slept three
hours and thirty-four minutes until a person asked (parked 1412); the
idle notice built against that fires at every backgrounded wait —
three notices for one idle, none a landing
(`docs/audit/2026-10-04-sequential-arm.md`). A done line is the
lane's, and the wait is what wakes a commander when the line does not
come — **and a `DRAFT <lane>` line on the waiter's stderr is a push
under a clear, never a landing** (Loop 3368: twice in one tranche a
lane's draft journal, pushed for its `DEEP` answer, exited the waiter
`LANDED`) — **so a done line that arrives while a wait runs stops the wait
(`TaskStop`) and re-arms it without that lane in the same turn**: all
sixteen of the twenty-ninth tranche's `LANDED` exits came after the
lane's own line, each a whole-context turn that learned nothing (parked
1695). **And a `DEEP <lane> <ctx>k` exit is answered in its turn**: one
line to the lane — journal as a draft (its head says `draft`, or a
`Left to do` heading stands anywhere in it: the waiter reads both, Loop
3925), commit, push, end the turn, **or,
if the item is finished, land instead** (Loop 3833: four of thirteen
`DEEP` lanes over three tranches were past their status and pushed the
landing, every one with its lane gate still running) — **and the draft
turn ends done, on "this session is done", never `blocked` and never
with a reply suggested** (Loop 3931, the sixty-ninth pass: lane-3919's
armed clear stood forty minutes on its own `blocked` row and suggested
reply, which ccc reads as a person's unsent draft and never submits;
the waiter exits `HELD <lane> blocked` with that remedy, where it said
`ENDED`) — and
the waiter re-armed with `--arm-after-push <lane>`, which arms `ccc
clear <lane> --then "continue item <N> from the journal"` at that lane's
next push and prints `ARMED` or `ARM-REFUSED` — **a push on a lane whose
own gate still runs is `GATING … held, not armed`**, read again at the
gate's exit, and a push whose journal is no draft is `PUSHED … a
landing, not armed` (Loop 3833 built; the sixty-fifth pass) — **and
`LANDED` needs the journal's `Lane verdict:` quote or the row's done
line; a push with neither is `PUSHED … progress, not a landing: its
journal quotes no lane gate yet`**, and a landing whose newest commit is
not the quote's exits `ENDED` with the row's line (Loop 3853 built; the
sixty-sixth pass: a fresh session's re-pin push read `LANDED` with no
gate run) (Loop 3526: `ccc clear`
refuses a lane with uncommitted work, so an arm in the answer's own
turn failed twice and the commander's line had already said "armed");
a lane's own arm is refused (DECISIONS 61) and five sessions over 300 k
took none (parked 1637, 1638); **a `HELD <lane> <range>` line before
any exit is a draft push still unarmed** — the re-armed wait with
`--arm-after-push` arms it at start when the row is idle and unarmed
(Loop 3765: two held drafts died with a wait that exited on the other
lane); **and a `GATING <lane>` note is a row that left `working` with
its lane gate still running, held and not an exit** (Loop 3753: 3747's
`ENDED` within a minute of `WAITING`, twice). **And a `STALLED
<lane> <min>` exit is answered in its turn**: one line to the lane —
the gate or capture it waited on has exited; read its log and land —
because a lost exit notice leaves a row `working` at `tempo=idle` with
nothing running, where no other exit can fire, and one sat 178 minutes
(parked 1871, DECISIONS 67) — **unless the lane holds a draft push,
when the stall is the arm**: the waiter arms the clear itself, prints
`ARMED`, keeps watching, and nothing is sent (Loop 3795: 3788's held
draft sat through two `HELD` exits and a `STALLED` with the row reading
`working`, and was armed by hand). **A message is never sent to a lane
beside an armed clear**: the clear fires on the row's idle and the
message lands in the fresh session as its second turn, which obeys it —
3788's fresh session was told "end your turn" and did, until a
correction ten minutes later (Loop 3796). A nudge and an arm are two
answers to one stall; the arm is the one that does not need the lane
to read anything. **And an `UNCLEARED <lane> <min>` exit is
answered in its turn**: one message to the lane carrying the clear's
`--then` prompt — twice in one tranche a cross-session clear fired and
its prompt never ran, and the new session sat on its `/clear` twenty
minutes until a message woke it (parked 2127, DECISIONS 69).

And the sentence the harness bullet ("A clear no longer kills a background
agent's running commands", `docs/LOOP.md`, "The driver") carried, which the
pass replaced with "what the waiter's exits mean now is
`tools/lanewait.py`'s header, which is the authority":

The waiter's `DRAFT`, `HELD` and `UNCLEARED` clauses in "the
  chain" were written against the old behaviour and are unverified (Loop
  4051).

## Retired 2026-11-14: brief kinds no item is booked under (a kind can be booked again: `tools/brief.py`'s header is what a driver reads)

From `docs/LOOP.md`, "The brief" (R6). The queue books a residue or
chapter item only when another track's frame needs one, and the blind list
reads open 0. What the text says that `tools/brief.py`'s header does not:
the reading kind's gate line (`--tests blind:: --no-widen`), which the
frame's `reading-item` section and `ALWAYS_TESTS` carry; the coverage
kind's pool and twin check, which the frame's `coverage-item` section
carries; the late-age pair's whole shape, which is DECISIONS 90's; and the
rubric's split between the worker's re-pin and the commander's line, which
the frame's `capture` section and the queue's maintenance bullet carry.
Verbatim:

**The fourth kind is `reading`** (entry 84), beside
`residue`, `chapter` and `sweep`: a lane that reads the never-entered
functions its document cites into claims that each name their
falsifying capture, and gates on `python3 tools/release_gate.py
~/code/fun/attrition/game --test-threads 4 --lane --item <N> --tests
blind:: --no-widen`. **The fifth is `coverage`** (entry 87): a lane
that retakes one pinned lobby at `cover=1` **on the click-free pool**
(entry 88: `cover=1` runs there since 3429, and a click is an `@click`
line since 3437), checks the
trace against its `cover=0` twin — `samegame.py --from` the first
unshared input, where the take sends one — and pins it into
`blind::TRACES`, so the functions a reading's captures-owed table names
leave `NEVER`; it gates on the same line.
**A late-age pair is a `residue` item that stands a word up** (DECISIONS
90): the Mongol pair's shape — its own start and long at `cover=0`,
`end:UNITS=3,GUYS=2` on a stride, the age held and read back,
`diff::<name>_pair` pinned at its first parting — scored by its first
try, its partings residue items on that word. **The rubric reads lockstep
games only**: the worker runs `tools/rubric.py` on its tree once the
word is pinned, names the types new to the ledger in its journal and
re-pins `census::RUBRIC_*`, and the commander writes the queue's
`Rubric:` line at the booking as it writes `Blind:` — the pass's
`--record` row stays the pass's.

## Retired 2026-11-14: the pass's first acts, the figures

From `docs/LOOP.md`, "Ratification, and the passes" (R8). The acts now
stand there as a numbered list, each with its command and its cite; the
figures earlier passes read (the compression's six minutes and 19 GiB, the
debug profile's 180,851 files and 74.2 GiB, the sixty-fifth to
sixty-seventh passes' `df -g ~` readings) are here, in the paragraph as it
stood:

**Its subagents' worktrees are removed at
their merge** (`git worktree remove`, before the pass's gate: the
fifty-second pass's, locked by a live `claude bg-spare`, refused the
fifty-third tranche's tenth booking gate until a person removed it, Loop
3545) **and the lane rows a drain left idle are reaped at the pass's
start** (`ccc rm <ref>` on a merged row; eight stood at the fifty-third's
drain, Loop 3565). **Its first act is the archives' compression,
backgrounded** — `afsctool -c -f -T LZFSE -J8` on `~/ron-data` and
`~/ron-golden`, six minutes and 19 GiB on 2026-10-17, never beside a
gate (DECISIONS 77) — **and the suite's re-timing beside it** (`python3
tools/suite_timings.py <install> --stale-only`, committed; DECISIONS 132
§6: on 2026-11-13 the file was four days old and 189 tests were untimed,
so every lane gate ran them) — **and the integration tree's debug profile is
cleaned beside it** (`cargo clean --profile dev`: 180,851 files and 74.2
GiB on 2026-11-04, the disk 108 → 144; the reflex rebuilds it in minutes)
**when `df -g ~` reads under the last pass's figure** (DECISIONS 104 §6;
the sixty-fifth read 114 at its start, 125 after both; the sixty-sixth
141, over 125, so the archives alone, 147 after; the sixty-seventh 138,
under 147, so both: 48,997 files and 24.9 GiB cleaned, 151 after)
— **and its table of the tranche's gates is
`python3 tools/gates.py <the commander's job tmp> --since <the last
pass's gate log>`** (DECISIONS 80), **and its rubric is `python3
tools/rubric.py --record "<the pass>"`** — the content view (ages held,
unit types seen, source groups wholly backed) as a row in
`docs/audit/rubric.tsv` and a table against the pass before, in the
record beside the clock; the queue's `Rubric:` line is the pass's to
re-pin and never a booking's (Ramon, the forty-ninth steer, DECISIONS 88). **And its blind list's open rows are scanned for references** —
`tools/trace/report.py <exe> refs -` over `blind::NEVER` net of
`RESIDUE` — **and the dead ratified by family, each row with the scan's
reason**, because 115 of 192 open rows were out-of-line copies no
capture could enter and three tranches had booked captures against the
list without knowing it (Loop 3465, the fiftieth pass, DECISIONS 89); a
residue row is a claim no capture can break, and one the console's
`!eval` or an `@` line can reach is struck, never restated on scope
(Loop 3473). 

## Retired 2026-11-14: phase 3's scoring and succession

From `docs/METHOD.md` (R10), which kept it "as `CLAUDE.md` stated phase 3
while it was open". Nothing under `crates/`, `tools/` or `docs/*.md` cited
the section by name. Verbatim:

As `CLAUDE.md` stated phase 3 while it was open. Every word it names is
closed and stands as a floor.

3. **Sim skeleton** — the rules of a match, mechanic by mechanic, diffed
   against the original's own per-frame dumps. **The score is ticks before
   divergence** on each of the two maps the finish line names — the lower
   map first, and the default item is its nearest divergence — pinned as
   floors in `rondata::diff` and stated first in `docs/QUEUE.md`. **Done when** a
   fixed-seed, traced human-versus-AI capture on two maps stays in lockstep
   — no position or order disagreement — for its full length. This is the
   long middle, and the number is how anyone can tell where in it we are.
   Closing the current captures is the milestone, not the phase:
   `docs/DECISIONS.md` entry 29 names the three counters that define the
   sim complete, and the renderer waits on them. **A pair that closes is
   succeeded by the one whose lobby reaches the most census rows no
   trace has entered** — it names those rows before its capture is
   booked, and it may vary more than one setting — and the AI's word
   is the newest pair's; a closed pair's pins stay as floors
   (`docs/DECISIONS.md` entry 53, amended by 61). **A third map is
   scored in the first pair's lobby beside them, and the held-out map
   is measured and never debugged against** (entry 54) — **and so is
   a held-out battery, at every pass**: games nobody tuned for, each
   scored by how far it runs on its first try, which is the number
   that says when minting pairs can stop (entry 61). **A game that ends closes
   with its closing state scored, and the lower map is the lower open
   word** (entry 55). **A closed map is succeeded by the same map in
   the newest pair's lobby, and the rules track stages the arms the AI
   track built and no walk holds** (entry 56).

## Retired 2026-11-14: the chain's branch delete and the whole gate's history

From `docs/LOOP.md`, "The chain" (S11, S7). The merged branches on origin
are Ramon's to delete or to allow (DECISIONS 129 §9), so the chain no
longer runs the delete as a step; and DECISIONS 132 §5 replaced entry 79's
every third landing, so its parenthesis of entries 72 and 79 went. The
chain's text as it stood:

`ccc rm <ref>`, and `git push origin --delete <the lane's branch>` —
**the push reads the gate log's own `gate exit 0` line first, never
the background task's exit** (Loop 3997: the seventy-second's drain
pushed a tip whose whole gate was red on `diff::audit::`, its check
keyed on the harness's exit line; a red tip on origin is a red tip the
next spawn inherits) — a
worker pushes its branch, `ccc rm` deletes only the worktree and the local
branch, and thirty-seven merged `origin/worktree-att-*` stood on 2026-09-25
(parked 727); **the classifier may refuse that delete** (`[Git
Destructive]`, from the commander's row and the steer's alike, Loop 3848):
a refusal is reported at the drain with the count, never retried — never a
raw `git merge`,

(DECISIONS 132 §5; every third
landing whose merge widened, before it)
(the thirty-fifth steer, DECISIONS 72: a scoped gate runs the timed
tests only when a merge since the last whole one can move a pin; the
forty-first pass, DECISIONS 79: a sweep or document landing in third
position drew the whole gate by position, twice in one tranche)

## Retired 2026-12-18: `docs/LOOP.md` as it stood, section by section

Moved whole by the night row `night-docs` (Fable 5.2, 2026-12-18, off
`6125ab724`; its report is `docs/journal/2026-12-18-night-docs.md`). On that
day `docs/LOOP.md` was 68,539 bytes, read whole by every driver, and about
two bytes in five were the rule: the rest was the case that taught each
rule and the history of numbers that had moved. The file now keeps the
rule, its tool and its decision's number, and **every section is below as
it stood, byte for byte**, so the case behind a clause is found here by
its decision's number or its bold phrase.

**What left with no live successor**, and why (everything else below still
stands in `docs/LOOP.md`, shorter):

- *The driver*: the stop's history (95 % from 2026-11-11, 85 % before) and
  the clear line's (230 k before DECISIONS 131 §6), figures of dates gone;
  "`fable` is Fable 5.2 on every row that named it", a rename done.
- *The brief*: the list of kinds no item is booked under and the sixth to
  ninth kinds' history; `tools/brief.py`'s header is the authority and
  names them.
- *The chain*: the measured minutes behind each gate rule; "A booking gate
  has nine steps" and the clock's waits, which the gate prints.
- *The lanes*: the batteries' triggers, second to eleventh, and the
  sixteenth's shape (every one of those batteries is closed; the trigger
  is `held_out::SUCCESSOR_AT` and its guard); the sixth row's heading in
  `docs/RECGAME.md` §13 (the sixth battery is closed); the sample's stop
  and its seat (the sample is whole: `Parity:` reads "the sample whole").
  These three come back as written here if a sample or a row of those
  batteries opens again.
- *Ratification, and the passes*: nothing; each act keeps its number.

**What `docs/LOOP.md` took from the queue's lanes line the same night**
(rules in force that this file had not carried): a lone range's note
(DECISIONS 193 §4), a take's section by `runs_section.py` (192 §4), a
recording's take playing fast (189 §1), a client item's row of
`docs/PLAY.md` and the one owner of `main.rs` (189 §4), a battery's takes
two at a time (188 §4, §5), a row that shares its seat's leaf (179 §5), a
lane asking `away.sh` (175 §3), and where a record ends (182 §7).

### `docs/LOOP.md`, "The driver", as it stood on 2026-12-18

**One session drives at a time.** Since 2026-11-12 (DECISIONS 126) the
driver is the `commander` row on Opus 5.5 and the pass is the `steer` row on
Fable 5.2, alternating on the integration worktree. The row that is live
books, merges, gates and pushes, holds the direction of the track it is
driving and spawns the workers; "the driver" below is that row. Entry 116
had merged the two rows because both had been live at once — a row not
cleared, a row woken. What holds them apart now: **exactly one row exists
in the tree, and a handover is a spawn and a reap** (DECISIONS 130, 131 §8;
Ramon, 2026-11-13). The row that hands over banks, writes the other's
opener to a file and runs `python3 tools/handover.py to <commander|steer>
--opener-file <file>` as its last act: it refuses an unpushed tree and a
background command still running under the row, reaps any other driver
row, and spawns the new one with the opener as its prompt. The new row's
first act is `python3 tools/handover.py reap <the old ref>`: stop, then
forget, never `ccc rm`, which reaches the tree. **No prompt is typed into
a pane and no row rests on its context.** Both ways of doing it otherwise
failed: a resting row was woken cold by its own background command an
hour later (312,347 tokens written, 2026-11-12), and ccc's clear types no
prompt onto a row that is already empty (the pass armed at 01:30 on
2026-11-13 never started). `tools/gate_run.sh` asks `handover.py check`
before every gate and refuses, exit 95, while two driver rows hold the
tree. `steer` writes in the tree only on a turn a handover opened.
**A driver row whose turn ends on an API error is spawned fresh by a
watcher with no model in it** (`tools/driver_watch.py`, DECISIONS 178 §9:
the pass of 2026-12-07 stood eight hours on two `529 Overloaded`
answers). `handover.py to` starts one on the row it spawns, and a row
born any other way runs `python3 tools/driver_watch.py start`. It stops
the stalled row and spawns its name again, never a prompt into the old
conversation, and the fresh row reads `driver_watch.py notes <the old
transcript>` first. **Its first firing was false** (DECISIONS 179 §2: a
second `steer` beside the driver, off the session file a `/clear` had
left behind). It reads the newest of the row's session files, wakes no
row while a later driver row holds the tree, and `handover.py reap`
stops the reaped row's watcher before it stops the row.

**Ramon steers at will, in this row.** A message he types here arrives
inside the running turn and is answered in it. A decision of his is written
to `docs/DECISIONS.md` before the next clear, because a clear forgets the
conversation. There is no second row to wake and no rule against talking
while workers are out.

**The driver banks, then clears itself.** Banked is all of: the tree
committed, the gate log's own `gate exit 0` read, the branch pushed and
`origin/main` fast-forwarded, the queue's handoff rewritten, and no
in-session builder in flight (whether a builder's handback survives its
driver's clear is untested, so none is cut near the line). A ccc lane may be out across a clear: the
handoff names it, its item and its waiter's arguments. Then the driver
reads `ccc clear <own ref> --status`, arms `ccc clear <own ref> --then "<the
queue's opener>"` as the turn's last act, and the turn ends (its own row
has a screen to clear; the other row is never cleared, only spawned). An arm fires
only on an idle row, so nothing follows it — **and the arming turn's closing
text asks nothing**: an ask leaves the row `blocked`, and an arm sat seven
hours on one (DECISIONS 118); what is Ramon's goes in the handoff. It is
asked only with `--status`, never cancelled; and a draft left in the prompt box, which ccc
never submits, is a permission-shaped block that goes to Ramon in the
closing message. **It clears at a milestone of the track it is driving, at
a supply boundary, and whenever its next turn would carry more than 400 k**
(230 before DECISIONS 131 §6: measured on four lanes cleared at 230 k, the
fresh session's re-reading cost more than the lighter requests saved, 7.77
USD against 4.27, because a token read again costs forty times a token
carried; the figure of 2026-11-09, 5.03 USD a landing with no deep session
and 10.61 with twelve, followed the item's size). **What is dear is a read
past the hour the cache lives**: a row or a lane that will sit longer than
that on a deep context is cleared first. Idle compaction is the fallback,
never the mechanism: a session that resumes summarised re-reads the queue
before it acts. **The line is asked at the gate** (DECISIONS 135 §2: the
driver of 2026-11-15 went 81 k → 536 k and never named it). Every gate
log carries a `Driver:` line with the row's context. **Past 350 k the
driver cuts no in-session builder**: the chain's next step waits for the
fresh row or goes out as a ccc lane, which a clear survives; the crossing
of 2026-11-15 came eleven seconds after a handback, and the builder cut
twelve minutes later held the row for the rest of the day. **At 400 k it
banks on that gate and clears; at 450 k `tools/gate_run.sh` refuses the
gate, exit 94**, and the way out is `python3 tools/handover.py to
commander --opener-file <file> --ungated`: the tip committed, nothing
pushed, the fresh row told to gate it first. **A pass asks it after its
acts and before each fork or take** (`python3 tools/ctx.py`; the pass of
2026-12-08 read 462 k at its gate and handed over ungated).

**Supply calls the pass, not a count.** `commander` hands over to `steer` when the
queue holds fewer designed items than the workers it would feed, when the
track's next step is undesigned, at a milestone, when a finding changes
the direction or the kill rule trips, or on Ramon's word; twenty landings
without one of those is also a boundary, as a backstop (DECISIONS 126 §4).
**The backstop is counted and refused** (DECISIONS 135 §1: fifty landings
passed it in silence). A landing is an item whose journal was added after the commit
that added the newest pass record, read off the two trees (DECISIONS 182 §2: two lanes merged as
fast-forwards hid six of 23 from a count of first-parent merges); `tools/brief.py` composes no brief at
twenty, and `tools/gate_run.sh` refuses a scoped gate, exit 93, past twenty
and the four seats. The driver books what is out, gates whole and hands
over to `steer`. **The whole gate runs once, after the last lane out is
booked** (DECISIONS 170 §9: the drain of 2026-12-01, third, gated whole at
22:07 with a lane out and again at 22:42, 31 minutes each). The count is on every gate log's `Driver:` line. When
Fable's week reads at its stop the driver exports
`ATTRITION_BACKSTOP_WAIVED="<the reading>"` and the handoff says so. The pass is a fresh context by construction, and the clear
before it is what makes its scoring a second look. What a pass does is
under "Ratification, and the passes".

**Who builds.** The driver holds the design and does not build in the
integration tree, where a half-done step would sit under every merge and
every gate. A build goes to a worker in a worktree of its own, and the
driver chooses the shape for each step:

- **An in-session builder** — the Agent tool with `isolation: worktree`.
  Its brief is the goal, the score it moves, what is ruled out and where to
  read, with the machine facts; never the frame. It builds red first, runs
  `tools/guard.sh` (which asks `cargo fmt` since DECISIONS 152 §6) and
  its own tests, and hands back its branch and tip.
  The driver merges it and gates once, at the merge; on a red gate it sends
  the builder the failing test, and the builder fixes in its own context. A
  builder never runs the release gate: whether one waits cleanly on a
  fifteen-minute gate is untested. The harness pins a builder's writes
  to the worktree it was given, so it names its branch
  `worktree-att-<N>` there and cuts no second tree (item 4514). lore does
  not index these
  spawns, so their price is the weekly window's delta, read before and
  after.
- **A ccc lane** — `ccc spawn --name lane-<N> --worktree=att-<N> --model
  <m> --effort <e>`, briefed by `tools/brief.py`, gating itself with the
  lane gate and landing by the worker's contract below. **`--worktree` on
  every spawn**: without it a lane runs in the integration checkout (Loop
  3837). lore sees a lane as a job, and Ramon can attach to it.

The model of each worker is said in user-visible text at its spawn, and
verified from its transcript, never from the spawn line. A builder on
another model takes that model's own default effort, not the driver's.

**The roster is Ramon's, set at a steer** (DECISIONS 116):

- **The driver**: the `commander` row, Opus 5.5. **The pass**: the `steer`
  row, Fable 5.2, spawned at a boundary (DECISIONS 126, 131 §8; entry 122's
  observer, given the tree for the length of a pass).
- **The chain** — start, checksum, orders and save on one lobby, to the
  milestone `docs/TRACKS.md` names — is the driver's own, built by
  in-session builders whose model is the driver's call for each step: Opus
  5.5 for a mechanical build, Fable 5.2 where the step is design. This is
  the pilot. It is not a controlled trial: it is judged by the chain's
  milestones landing with every floor held, and by points of the weekly
  window a milestone.
- **The lanes**: three ccc lanes, Opus 5.5 at `--effort high`, under the
  frame — four workers with the chain's builder, confirmed at the pass by
  load (DECISIONS 129 §1). **At most one lane holds an item the queue marks
  whole**; a scoped item that finds it must touch `crates/sim` says so
  before it builds, **and in its done line, and its gate stays the brief's**
  (DECISIONS 132 §6: no lane gates whole but a `structure` lane; two that
  did sat 18 and 21 minutes on the host-wide lock before a twenty-minute
  run, and the booking gate ran the same tests again). A `--lane --whole`
  gate still takes that lock and prints `Whole lane: waiting on <holder>`. The trial
  tranche ran four of nine lane landings whole and read two false reds
  under a load of 46 to 51 on 16 cores. One lane at medium was the control: 27
  tranches of that roster read 7.25 USD a landing (lore, 2026-11-09); the
  nine lane landings after the reset read 8.36.
- Never Sonnet on a reading or an adjudication.

**One kill rule rides with the pilot, and a soft stop with the week**
(DECISIONS 121, which removed the window's kill rule). The rule: a floor
that falls with no named regression and is pushed — on it the chain goes
to an Opus lane under the frame, and Ramon is told at once. **The stop:
99 % of the weekly window since 2026-11-13 (95 % from 2026-11-11, 85 % before), Ramon's to move
at will by a word on this row.** **The day's budget: about fourteen points of the week a day,
since 2026-11-14 (Ramon, DECISIONS 134 §1).** The driver reads the week at each booking; when it reads
more than fourteen times the days begun since the reset, the driver is ahead of the day's line and
drains and banks as at the stop, until the next day begins. **The day's line carries no margin**
(DECISIONS 135 §5): the three points below belong to the wall, which kills what is in flight; the
day's line is cumulative, so the driver refills while the week reads under it and what is out when
it is reached lands over it. **A wake is a spawn** (§4): a driver ahead of the line banks and
clears itself with `ccc clear <own ref> --then` a prompt that does one thing, `CronCreate` a
one-shot for the next 06:07 −05:00 whose whole prompt is "Run `python3 tools/handover.py wake` as
your only act; if it exits non-zero, send one push notification quoting its last line; end the
turn, asking nothing". The cron fires into the row as it then stands,
whatever its model or its conversation, and that row hands over to a fresh `commander` with the
queue's own opener. The opener itself is never a cron's prompt. **The row it fires into is
`commander` itself, so the spawn says `--allow-duplicate`** (DECISIONS 136 §1: the wake of
2026-11-16 was armed and fired, and exited 1 on ccc's refusal of a name a live job in that folder
answers to; nothing told Ramon, who woke the row by hand three hours later). **A driver settles Codex's branch before it briefs a lane**
(DECISIONS 142 §2): `brief.py` refuses while a `codex/*` branch is ahead of HEAD; one HEAD is an ancestor of is fast-forwarded, gated
whole and pushed first, and its item numbers are taken. **Fable's week stops at 90 %** (the same
entry): at it the steer row starts no pass, and one in flight writes its record and hands back. At or past the stop the driver cuts no builder and refills no lane; what
is in flight finishes and is booked; the driver banks and ends its turn
with a report. Inside three points of it nothing is cut that cannot be
booked before it. The wall is never met mid-work: it kills every agent in
flight, and the resume is the dear part. The handoff reports the window's
reading, the stop, the pace against the reset and what each step cost. No
driver changes the roster or the worker count: it scores them and
recommends under "For Ramon".

**Three things reach Ramon at once**: the kill rule tripped, a
permission-shaped block, and a gate still red after its second commit.

**`origin/main` is the trunk, and it is always a gated tip.** The driver's
branch is `worktree-replan-pdb` for history's sake. After every green gate
it pushes the gated commit to that branch and to main — `python3
tools/handover.py push <log>`, a fast-forward only — because a harness-made
worktree branches from `origin/main`, and a main left behind starts a
builder on a stale base. The root checkout is Ramon's to pull. Renaming the
branch is his: a remote branch delete is refused from every row. **The gate
asks** (DECISIONS 151 §3): `handover.py check` prints a `Trunk:` line and
`tools/gate_run.sh` refuses any gate, exit 92, while `origin/main` is behind
the pushed branch. It stood 137 commits behind through seven green gates on
2026-11-22, each of which pushed the branch.

**The harness moved under this file** (Claude Code 2.1.300 to 2.1.321, read
on 2026-11-09). What changed, and what it makes of a clause below:

- **A clear no longer kills a background agent's running commands.** A
  gate under an armed clear keeps running and its exit reaches the cleared
  session; what the waiter's exits mean now is `tools/lanewait.py`'s
  header, which is the authority.
- **A message to a running background agent arrives at once.** A line to a
  lane whose gate is running now wakes the lane mid-gate, at a full context
  read. It is sent only when the lane must act before its gate exits.
- **A subagent on another model takes that model's own effort.**
- **Idle compaction** summarises a resting session over 200 k. The driver
  clears before it rests, so it should not apply.
- **`fable` is Fable 5.2** on every row that named it.

### `docs/LOOP.md`, "The brief", as it stood on 2026-12-18

**A brief is composed by `tools/brief.py`**: the frame
(`tools/brief/frame.md`), the item in the queue's own words, what is
reserved, and the commander's note of what the item alone needs — never
the previous brief, copied and edited. The frame and the checklist
behind it (`docs/audit/README.md`, "The brief checklist") are the pass's
to write, and a test holds every row of the one to a section of the
other; a worker's "for the Loop" line that names a brief's omission is a
candidate row the pass reads in the journals (there is no Loop backlog:
DECISIONS 125 §3). **The kinds and their gates are `tools/brief.py`'s
header**; the ones no item is booked under now (`reading`, `coverage`, the
late-age pair's shape, the rubric's re-pin) are retired to
`docs/audit/2026-11-09-loop-retired-clauses.md` ("Retired 2026-11-14: brief
kinds no item is booked under"). **`structure` and `render`** (Loop 4022)
**and `start` and `input`** (DECISIONS 128 §7) **are the sixth to ninth**:
a start lane gates on its own filters since DECISIONS 132 §6 (`--lane
--whole` before it), an input lane scoped with the capture section. **A
need for the queue lane again is a steer, never a lane's redirect** (item
3485, DECISIONS 89).

**A brief carries the tranche's own `For the Loop` lines** (DECISIONS 180
§4): `tools/brief.py` reads the journals added since the newest pass
record and pastes each line, newest first, to 3,000 characters. A journal
is read by the pass a day later, and a lane briefed an hour after a
landing read none: item 5130's emulated tick stopped where item 5127 had
written the way round, and item 5124 found again the print prefix item
5122 had spent two runs on.

**A builder's brief is not composed from the frame.** The driver writes it:
the goal, the score, what is ruled out, where to read, the machine facts,
red first, what to hand back, and the lane's depth row (`python3
tools/ctx.py` after the first act; DECISIONS 135 §8: a builder cost 10.70
USD against a lane's 6.67, and one was at 265 k when told to wrap up). The frame's rows are the method of a word
lane, and a chain step is not one.

### `docs/LOOP.md`, "The worker's landing", as it stood on 2026-12-18


**A worker's landing is verified by refs and announced by the worker.**
Before reporting, a worker states its tip SHA and that `git log
<base>..<branch>` is non-empty — or, for a capture or a reading, where the
product is — and then sends its commander a one-line done message: a
report that only sits in the worker's own transcript has told nobody, and
a session's state is not a signal. **A worker commits before it gates**
— the gate's verdict is a second commit or an amend — so a lane that dies
mid-gate has its work on its branch and not on its floor; a gate's
notification was lost once and the work sat two days. **A gate's exit
is read before anything says pushed**: the gate is a background task
whose exit ends the wait, so a closing message written while it runs
has not landed, and a wrapper that echoes the exit has hidden it
(parked 574). **A gate that is running is not stopped for a base that
moved**: the lane takes `ccc update` at the gate's exit, lands on that
verdict if the update is clean and says which base the gate ran on, and
gates again only if the update conflicted — four were stopped in one
tranche, on no rule (entry 56). **A conflicted update is taken with
`ccc update <ref> --keep-conflicts`** (exit 3, the markers left in the
worktree): the lane resolves, `git add`s and `git commit`s the merge
itself — its own `git merge` is what the classifier denies, and one
lane sat 86 minutes for want of this (parked 1315; ccc 0.1.38). **A
`Base moved:` whose every shared path is a row list on the base's side
lands on the gate's verdict** (Loop 3694, the sixtieth pass): the
line names them — a row list's added rows, a document, a capture's
row, the census pin, and the held-out pins where git merges them clean
(`held_out.rs`, item 4598: their tests hold a row's whole lines and first
parting and print the rest as drift; **and each battery's own
`held_<ordinal>.rs`**, DECISIONS 180 §2: the rule named one file, the
batteries from the sixteenth pin their rows in their own, and ten of the
twenty-one landings of 2026-12-08 name a gate refused or voided on
`held_eighteenth.rs`, four after its release step had run) — and the lane updates with `--keep-conflicts`,
keeps both sides' rows, re-pins, runs `tools/guard.sh` and lands,
saying which base the gate ran on; the booking gate is the check on
every merge. A removed row or any other path is still an update and a
second gate. **A message that
arrives during a gate says it is to be applied after it**, and the worker
holds its write-ups until the gate exits. **An instruction about what to
start is never one about what to stop**: "pause new lanes" is answered
by not spawning and "when is the capture lane free" with a time read
off the lane lock, and neither by a message to a running worker — a
question about a resource is not a request for it (parked 507, the
eleventh pass). **An action announced in a
closing message is performed in that turn or it has not happened.** A
worker that has not landed **ninety
minutes** after its spawn sends a one-line status instead — the item, the
step it is on, whether a gate is running — because two lanes on one box
stretch every lane's wall clock, and wall clock is the one signal a
commander cannot read. **A lane lands on a `Lane verdict:` its gate
printed** (DECISIONS 157 §4): a gate that stops at the guard has run none
of the lane's pins, prints what to do instead, and `docs_guard` refuses a
lane's journal that quotes no printed verdict; item 4650's lane landed on
filters run by hand and the booking gate went red on two pins no gate had
run. **A row a lane's rule moved is the lane's to pin** (DECISIONS 161
§2): `tools/repin_held.py <log> --row N --write`; a lane refused that
lands on that one red and names it, and the driver re-pins on the merged
tree before the booking gate — item 4770's lane waited 256 minutes on a
person for a pin its rule had made whole. **A worker's story is its own file**,
`docs/journal/<date>-item-<N>.md`; it touches neither `docs/JOURNAL.md`
nor `docs/QUEUE.md`, and the numbers it reports are the commander's to
book and to write on the scoreboard line. **A number a worker reports is
measured on the tree after its last `ccc update`**, or the report says
which tree it was measured on — an attribution taken against a moving
base is unreliable in both directions. On the commander's side, **merge,
book, spawn, gate, push and reap are one chain**; a reap left for "before the next
spawn" is a reap that does not happen. `docs/DECISIONS.md` entry 34.

**A word may fall on a named regression** (DECISIONS 104 §2; rule 864,
`docs/audit/README.md`): a landing whose value diff closes a standing row
on the widening, whose fall is named by its frame and cause with a probe
that reads above the old word, and whose new word books the next item,
lands with the floor re-pinned down and the queue's line reading "a named
regression from <old>" until the word passes it again — 3814 took the
third melee 755 → 718 that way. Holding the old word by leaving a right
arm out is the parity gate the thesis names; landing the probe would pin
what does not exist.

### `docs/LOOP.md`, "The chain", as it stood on 2026-12-18

Written for the commander; the driver runs it for every ccc lane. The
waiter's exits, and what answers each, are `tools/lanewait.py`'s header,
which is the authority (Loop 4051 and 4055 ruled closed by the pass of
2026-11-14).

**A session's booking gate is `zsh tools/gate_run.sh <sha> <log> [--scope
last]`, never the bare `release_gate.py`** (DECISIONS 135 §3): the script
asks the rows, the backstop and the driver's depth, runs the gate in the
gate tree and clears the disk after a green one, and `release_gate.py`
refuses a session that goes round it. The tranche of 2026-11-15 ran 34
gates bare on the queue's own stale line, and the disk fell 108 GB.

**The booking gate takes every landing that is merged when it starts**
(DECISIONS 131 §4). The tranche of 2026-11-12 ran eleven booking gates one
landing at a time, 334.9 minutes of gate in a span of 413: the gate bound
the loop, not the workers. The driver merges and books every lane and
builder that is done, then gates the tip once and pushes it; a red names
its test, and the driver reads which merge moved it before it sends anyone
a line. **The pins a merge moves run first, and the gate runs them** (the pass of
2026-11-15; `release_gate.py`'s `MERGE_PINS`): the census pin, the packets'
wiring, `diff::floors`, `diff::transfer` and the ages pins, 109 test-seconds,
as a booking gate's own step ahead of its release step, which does not run
when one is red. This was the driver's to do by hand, and two booking gates
of 2026-11-15 went red on such a pin after thirteen minutes each (two of
the tranche of 2026-11-12's three reds before them, and gate-4205's 19.8
minutes). `diff::coverage` (266 s) is not in the list. **The clock test
runs last, and alone only after a red**: a booking gate leaves it out of
its release step and measures it as a final step, first beside load under
a lease of two slots, and once more under a draining lease of the whole
host budget only when that is red (DECISIONS 136 §2; the log's `Clock:`
line says which). A broken first session waits up to 30 seconds for the host
to quiet in the booking probe, or 600 seconds in a lane or an exclusive
attempt, before measuring again (TEST_PERFORMANCE, item 4638). It broke two booking gates at loads of 13.5 to 15.6
beside lanes and reads p99 14 ms alone; drained on every gate, it waited
60.6 of eight gates' 193.3 minutes for the longest lease on the host to
end. A booking gate has nine steps. **A lane that keeps the client crate
runs the clock the same way and never drains** (DECISIONS 154 §4): its
release step skips it, a `clock` step follows under the two-slot lease,
and a red there is printed on the `Clock:` line and left to the booking
gate. Two client lanes of the tranche of 2026-11-23 landed on a gate
that exited 1 on a clock run beside their own test threads, on their
own reading of the log.

**A booking gate is scoped, and the whole gate runs at a drain and at a
pass** (DECISIONS 132 §5). A scoped gate widens to every timed test on any
path that can move a pin; what the whole gate adds is the caches' verifiers.
Of nine red verdicts in the 43 gate logs of 2026-11-11 to 11-13 none was a
test a scoped gate skips, and the verifiers caught nothing: 20.0 minutes
against 33.0, by the medians. **A lane's own gate runs its brief's filters,
the paperwork guards and whatever the timings file has never timed**
(§6): the rest is the booking gate's, on the merged tree. **Its guard step
runs the lane's own cheap pins before the release step** (DECISIONS 180
§3: the packets' wiring, the corpus pins and the lister of raw opens, ten
test-seconds; three landings of 2026-12-08 named a packet their take had
filed only after a release step of 34 to 48 minutes). **A row's item is
marked scoped, and its brief names every open battery, the game-end
count and the batteries' list guards itself** (DECISIONS 181 §2: four
lanes each ran the whole timed suite, 26 release steps in 1,417 minutes,
and over 43 landings that run caught one test the scoped set leaves out; two booking gates red on
a test the mark left out put it back to whole). **A built example runs
as `zsh tools/check.sh probe <name> …`, one slot of the twenty** (181
§3: a 46 s print waited 2,536 s behind eight). A red at the
booking gate names its test; the fix is its owner's second commit, and a
merge whose fix is not in hand is reverted (`git revert -m 1`) and lands
again with it.

**A tree's corpus is what its own ledger names** (DECISIONS 132 §3;
`rondata::corpus`). From run 1546 on, a capture in the shared archives
counts in a tree's tests only when that tree's `docs/RUNS.md` heads a
section with its exact run token, so a capture filed by one worker is
skipped and printed by every other tree until the filing branch merges
(run1575 and run1576 turned four gates red on 2026-11-13). **Each run
token takes its own heading or is named in one; a range is not expanded.**
A recording a capture leaves in `Logs\` carries no run token and is not
covered: a capture that plays a file removes the `.rcx` it left, or says so.
**A held-out row's take is read the same way** (DECISIONS 171 §3): a take
with a receipt, no pin and no section in the tree's own `docs/RUNS.md` is
another tree's, skipped and printed by `held_out`'s scorer, and a tree that
heads the run owes its pin in the same commit. The tenth's rows were named
by run number alone, four of them were filed under running gates of
2026-12-02, three gates went red in trees that could not have pinned them,
and the driver ran no gate for two and a half hours until the last pin
landed.

**The gate clears the disk** (DECISIONS 128 §1). After a gate that exits 0,
`tools/gate_run.sh` runs `tools/disk.py`: every oracle cache generation but
the gated build's **and those a process read within twelve hours** leaves
both archives (DECISIONS 129 §2: for a tranche the sweep removed the
generations in-flight workers were reading, 130 to 239 a gate, and they
rebuilt cold), and a builder's tree whose tip is
merged and whose tree is clean is removed with its branch. **Before any
gate, `disk.py --lanes` removes the `target/` of every merged, clean lane
tree** (DECISIONS 164 §6: a lane's `att-*` tree is `ccc rm`'s at the
chain's end, its build output stood through its booking gate, and the
tranche of 2026-11-29 read under 30 GB twice); the tree and its branch
stay. The log's
`Disk:` lines say what went and what is free, `LOW` under 30 GB; the driver
reads them beside `gate exit 0`, **and `Host top:` beside `Host load:`**:
the five commands with the most CPU at the gate's end and start, which is
how a tranche learns what loads the host past the budget's twenty slots.
**A timed test that fails "unmeasured, re-run" is the host, not the
client** (DECISIONS 129 §3): the gate is re-run when the load has fallen,
and nothing is diagnosed. The disk read 0 GB inside a builder's run
on 2026-11-12: about 94 generations stood in each of 133 caches and seven
merged trees held 40 GiB of build output, and nothing removed either. A
capture is never removed this way (entry 84 (iv)). **A capture is filed
once**: `filerun.py` makes the archive's name a hard link to the take's
file (DECISIONS 155 §6: 1,785 captures stood twice, 19.2 GiB on disk).

**The commander's chain is ccc's, and it is one line.** **A done line is
checked against origin before anything is merged** — `git ls-remote
origin refs/heads/<the lane's branch>` prints the tip the line names,
or the lane is told to push and the waiter's `LANDED` is waited for
(Loop 3503: three lanes of the fifty-first tranche sent their done line
with the tip on the local branch only, `ccc merge` read the local ref,
and a reaped worktree would have held the only copy) — then `ccc merge <ref>
--no-ff`, the booking commit, **its queue edit made by `python3
tools/book.py <item> --with <the next word's file> --line <old> <new>`**
(DECISIONS 159 §3: the item leaves, its successor stands where it is told,
a scoreboard line's words change, and a booking that would touch any other
item is refused; a script of the driver's own deleted the item after the
one it booked), **the spawn that refills the lane, cut off
that commit** — `python3 tools/brief.py … > brief.md && [ -s brief.md ]
&& ccc spawn … - < brief.md`, because a brief the tool refused (exit 2,
nothing on stdout) fed to `ccc spawn -` makes a promptless `draft` row
that sits until a person looks (Loop 3434, entry 88) — the gate to a file — **`--scope last --test-threads 8`
on a merge, tier 1 (189 §2), and the whole gate, no `--scope`, at the drain and at a pass** (DECISIONS 132 §5). **`last` is the
commit the last green gate ran on, whole or scoped, which the runner reads off the logs beside its own; it
refuses a base that is no ancestor, exit 91** (DECISIONS 168 §5: the clause named the last whole gate, a
tranche of seventeen booking gates was scoped to the pass's commit, and every one ran every timed test, five
client landings among them, 479.9 minutes against 294.9) — **`python3 tools/handover.py
push <the gate's log>`**, which sends the commit the log's green verdict
stands on to the branch and to `main`, reads both back, and refuses a red
log, a lane's and a commit off HEAD's line (DECISIONS 177 §5: a booking
went out a minute before its gate and `origin/main` stood red for seven;
Loop 3997: a drain pushed a tip whose whole gate was red, its check keyed
on the harness's exit line; never `ccc push`, parked 1742, 1492) —
`ccc rm <ref>` — a worker pushes its branch and `ccc rm` deletes
only the worktree and the local branch: **the push deletes the lanes'
merged branches on origin** (its `Pruned:` line, `tools/prune_origin.py
--lanes`; DECISIONS 187 §3, Ramon's word) and no hand does: one took a
branch the trunk did not hold yet — never a
raw `git merge`, never a hand-rolled reap, **no
spawn and no `ccc update` between the merge and its booking commit** (the
tree is red in that window), and **nothing under `docs/` is edited while
a gate runs**: the handoff is rewritten before the gate, not during it.
**A reap that refuses is a lane with work on the floor**: a killed lane
looks exactly like one that never started, so a handoff never says a lane
produced nothing until `git status` in that lane has said so. **A brief
reserves what two lanes could take in silence** — the run number and
the section number when another lane is in the same document, **and a
reserved section is one of the document's stub pool** — `## N. Reserved
for the next item on the <track> track`, landed six deep at a tranche's
opening and refilled when two remain, assigned by number in the queue's
words and never by an edit to the document, because a stub appended
beside the one a lane is rewriting is an adjacent hunk and a conflict
every time (parked 1491, 1718, 1741: seven of twenty-four merges backed
out; `docs_guard` holds the pool at two) — **and
code is not fenced**: two lanes in one
module merge, or conflict out loud at `ccc update` or at the gate; the
lane that lands second takes the update before its gate; a brief says
where the other lane's word sits as information, no grant is asked or
given, and **a worker never hands its word over for where the code
sits** (`docs/DECISIONS.md` entry 55). **And a brief tells the lane
where a finding goes**: a `## Parked` row of its own journal file,
`- **<item><letter>. title**`, and one line under the mechanic's "What is
not established" when it is about one. There is no parked file and no
pool of headings (`docs/DECISIONS.md` entry 125): every lane appended to
that one file, three merges of one tranche backed out at its tail (parked
1812, DECISIONS 67), and by 2026-11-12 it held 1.49 MB. **A pinned
constant and its comment are the worker's to re-pin; the queue's lines
are the commander's to write**, and a worker whose gate is red only on
those lines has done its half — **which its gate says, under `--lane`,
in a `Lane verdict:` line the landing quotes**; "red only on your
lines" is never the worker's own reading of a log (parked 969). The
re-pin is split on purpose: **the
word's delta in the constant's comment, the word's block in the
widening test, and each says which** (parked 513). `ccc spawn --json`'s answer is never filtered — the
id lore's lineage reads is not the one the commander reads. **A booking
commit is never amended once another lane is live**: a lane merges the
base it sees, and a rewritten base leaves that merge parented on a commit
that no longer exists; a red gate on the booking commit is a second
commit. **The spawn follows the booking commit, and the gate runs
beside the new worker**: a landing frees a lane, and the turn that books
it refills it with the queue's first unstarted item on that track,
before its own gate — a lane stood empty through every booking gate of a
tranche — **and only while the landings so far plus the lanes live are
under twenty**, so the tranche drains together and no lane runs alone
(the thirty-ninth tranche's twenty-first ran an hour by itself; Ramon,
DECISIONS 77). **And a spawn is followed by a wait on the lanes** —
`python3 tools/lanewait.py <every live lane>`, backgrounded, re-armed at
its every exit. **Its header is the authority**: every exit (`LANDED`,
`ENDED`, `HELD`, `QUIET`, `DEEP`, `STALLED`, `UNCLEARED`) and every line
that is not one (`WAITING`, `PUSHED`, `DRAFT`, `ARMED`, `ARM-REFUSED`,
`GATING`), each with its answer and the case that taught it; the
clauses this file carried are retired to
`docs/audit/2026-11-09-loop-retired-clauses.md` ("Retired 2026-11-14: the
chain's waiter block"). Three rules the tool cannot hold: **an exit is
answered in its turn**; **a done line that arrives while a wait runs
stops the wait (`TaskStop`) and re-arms it without that lane in the same
turn** (parked 1695: all sixteen of the twenty-ninth tranche's `LANDED`
exits came after the lane's own line); and **a message is never sent to
a lane beside an armed clear** — the clear fires on the row's idle and
the message lands in the fresh session as its second turn, which obeys
it (Loop 3796). A red booking gate is a second commit and one line to every
live lane to take `ccc update`; **a landing that arrives while a gate
runs is merged at the gate's exit**, never under it. The turn does not
end with a lane empty and the queue not, and it never asks whether to
continue — the queue's opener is the answer.

### `docs/LOOP.md`, "The lanes", as it stood on 2026-12-18

**The worker count is Ramon's** (DECISIONS 114, 116 and 129 §1): the
roster above holds the count. A pass reports the
shape of the waiting and recommends; it does not move the count. The rule
that added and removed a third lane on waiting minutes is retired, with its
history, to `docs/audit/2026-11-09-loop-retired-clauses.md`: it moved the
lane five times in eight tranches without naming what it waited on, and
what it waited on was the gate.

**Lanes are independent**: each lands, is chained and is refilled without
reference to another's state, and the only coupling is the merge and what
the brief reserves. **A capture that is running is never stopped halfway**:
a reprioritisation stops future captures only. **A finding the driver would
raise at a pass is written in the turn it is noticed, in the journal file
of the item it came from or in the handoff's `For the pass` part, never in
a pass record of its own making: the record is the pass's to create, and
adding one zeroes the backstop's count (DECISIONS 135 §1)**;
a journal's own "for the Loop" line stays in the journal and is filed
nowhere (`docs/DECISIONS.md` entry 125). **A handoff banked for a pass
carries a `For the pass` part, and its counts are the tables'** —
`tools/gates.py <tmp> --since <the last pass's gate log>` and `tools/tranche.py --base <base>`, pasted
after `lore index`, never a count from memory, **and the tables' files
go beside the gate logs** (`~/Library/Caches/attrition/gates/`), never
in the job's temp directory, which the new row's reap removes
(DECISIONS 154 §8). **A waiter on a lane is
armed with `--deep 400`** (DECISIONS 131 §6). **A `--no-widen` lane gate
keeps the widenings itself when its branch moves the sim's source**
(DECISIONS 134 §3; every test ending `_widened_whole` or `_walked_whole`
since 135 §6): a brief carries no line for it. **And it keeps the pins
that count the shared corpus, whatever its filters**
(`release_gate.CORPUS_PINS`, DECISIONS 178 §2: item 5099's two start
dumps passed its lane gates and turned its booking red twice); their
reds are the worker's, and a test that lists the corpus is classed in
`tools/explore/test_corpus_pins.py` before a gate is green. **A lane lands one act, so
an item's stop rule is the driver's to count** (DECISIONS 145 §4): two
landings running on one item's line that move no number end the line. The
driver says so at the second booking and seats what the queue's order names
next. **The count is of builds** (DECISIONS 157 §3): a landing that ends at
its first act under entry 134 §9 and names a term with both sides' values
is not one of the two, the item after it builds before it reads, and three
landings running with no build end the line (row 93's line was ended on a
reading and a packet, its one-term build never begun). **A measure an item
carries beside its build, left unbegun by two landings, is minted as an item
of its own** (DECISIONS 169 §6: the kinds measure rode items 4923 and 4932
and each ended on its context at its last take). **On the sample the number is the `Parity:` line**, its lowest
first parting or its draw word: a landing that moves some other line's
first parting and neither of those counts toward the two (DECISIONS 148
§5: four landings left the score on units 4248), **and the count of games
whole is never the number** (DECISIONS 151 §1: a seat was stopped on two
landings that each moved the first parting, because the count read 36 of
39 across both). **A sixth row's landing writes under its own
row's heading in `docs/RECGAME.md` §13 and touches nothing above
them** (DECISIONS 154 §6). **A row's ranges take
keeps the lines its score parts on**, by the arguments `score_recording`
prints, never all twelve: the disk is the limit, and a whole take reads
9 GB while it runs (DECISIONS 148 §4). **A take past 12,000 keeps the
lines of the row's first parting and the next two lines to part**
(DECISIONS 170 §5: every parted line to 24,000 is about 27 GB raw, 1.14 GB
a thousand frames on run1949, and the units line 0.12; 180 §7: the first
parting's alone left out the line row 92's next word fell on, and a brief
that asked every line of run2270 asked about 60 GB raw of a disk over its
budget). **It runs to the row's last state
and is taken once** (DECISIONS 158 §2): an item books a take only for a
row with no ranges record to its last state, and a window is a packet's
or a log's. Row 88 took six window takes for six words, 1,558 s of game
and 18.8 GB, where row 93's one take to 12,000 ran 989 s and keeps 1.6
GiB compressed, and rows 93 and 133 landed nine words on one take each.
**The runner refuses a ranges take on its raw peak, not on a figure in a
clause** (DECISIONS 159 §2): the record is written raw while the game
plays, about 1.2 GB a thousand frames, and filing splits and compresses it
to a seventh, so `unattended_capture.py` asks for the peak above the disk
tool's low mark of 30 GB before it takes the lane (45 GB for a take to
12,000) and nothing after the take is filed. **A held-out game's found column is never re-pinned** (DECISIONS 144
§2, 145 §2): a worker moves `SCORES[k].moved`, the driver writes the
`Parity held out:` line, and the second battery (rows 10 to 150) is taken
when the first reads 4 of 8 now, or on Ramon's word; the third (rows 5 to
145) when the second does (DECISIONS 147 §2); the fourth (rows 15 to 155)
when the third reads 7 of 8 (DECISIONS 148 §2); the fifth (rows 3 to 143)
when the fourth does (DECISIONS 149 §3); the sixth (rows 13 to 153) when
the fifth reads 4 of 8 (DECISIONS 151 §6), recorded to 12,000 where the
five before stop on 6,000, its human scripted (DECISIONS 152 §4: the
sample parts past the end of every held-out game; Ramon, 2026-11-22);
the seventh (rows 8 to 148) when the sixth reads 4 of 8 (DECISIONS 153
§6), its human ordering through the game (154 §7; item 4600); the
eighth (rows 18 to 158) when the seventh reads 4 of 8 (DECISIONS 155 §2); the ninth (rows 6 to 146) when the
eighth does (168 §4); the tenth (rows 16 to 156, to 24,000) when the ninth does (169 §4); the eleventh (rows 1 to 141, the tenth's seats and length, its human building, training and researching as well) when the tenth does (171 §5), its shape Ramon's until its declaration. **A battery's first leaf is seated after its last row is pinned as found, and the battery joins `SPENT` at that leaf, never at its declaration** (170 §3, §4: the tenth was folded in the commit that declared it, six rows untaken, and the headline read 79 of 88 where the rule reads 78 of 80; `a_battery_with_a_row_s_leaf_test_is_spent` holds the list both ways). **A battery whose eight read whole as found folds at its last row's pin, on `held_out::WHOLE_AS_FOUND`** (176 §2: the fifteenth's eight agreed and stood off a headline that counts the declared set; `a_battery_whole_as_found_folds_at_its_last_pin` holds that list both ways). **The sixteenth (rows 7 to 147) leaves the small map**: the Standard size and four seats, its shape Ramon's until its declaration (176 §3: all 120 held-out games and every capture on disk are `MAP_SIZE 2`). **A battery past its trigger has its
successor's item in the queue, and a guard holds it there** (`a_battery_past_its_trigger_has_its_successor_in_the_queue`,
DECISIONS 166 §4: the seventh read 4 of 8 or more at eight passes from 2026-11-25 and the eighth was neither taken nor refused),
**and a pass that finds the newest battery one row from its trigger books that item itself** (169 §4: the guard turns
red inside a tranche, where no pass stands to say what the next battery changes). **A set that reads whole is read by its next battery as found** (DECISIONS 167 §2: the fifth, sixth and seventh each came 1 of 8 whole on the first score, so a whole set says nothing of the game after it). **The seats go by states short of the end** (DECISIONS 163 §2; by first parting before it, 153 §2): a game one
line or one field from whole first, then the game with the fewest states
between its first parting and its last state, the sample outside the order and seated by a pass (on the chain's seat
to 2026-11-29; DECISIONS 164 §2 gave that seat to a third row and the sample the first seat a row frees). **A pass
reads each open game's lines beside its first parting** (164 §2: rows 53 and 93 parted on one leaf each, their lines
agreeing for 4,006 and 1,241 states past it, and the games read 19,380 states short by first parting where their
worst lines disagree on 14,239). The
first-parting order seats the game furthest from whole: fifteen row landings
on 2026-11-28 bought 7,128 states and no game, a row that parted deep buying
as much a landing as one that parted early (575 against 610, where 153 §2
had read 190 against 732), and the headline counts games (the rank entry
155 §4 gave a row near its end went on a two-landing bet, 156 §4; this
order was scored at the next pass by the games that came whole: one of
its two rows, in two landings, 164 §1). **The queue's unseated row items
stand in that order, and a guard holds the file to it**
(`the_handoff_s_unseated_rows_stand_in_the_seats_order`, DECISIONS 157 §2:
item 4618 left the seventh's row 148 parting on one line, and five
landings later the handoff listed its item last); the booking that moves a
row's first parting moves its paragraph. **Before that order, an item
whose first act an instrument on disk has already named, a probe's
table or a seam no whole row enters, takes a seat**, the one that
reaches the most open rows first (DECISIONS 156 §2: three landings
each found by a take of its own a piece the pass's probe had listed
under an unseated item, 313 of a tranche's 553 states), **when a row
enters its hook before its first parting or within 100 states past it**
(DECISIONS 157 §5: three such fixes moved no first parting at their own
landings, and the rows then walked through hooks 17, 23 and 90 states
ahead; one 988 ahead waits). A seat that frees takes the first unseated
item in the queue's order, and the sample's before a hand-over
when no row's item stands. **With no row's item unseated, a freed seat
takes the readings' ledger, a family an item** (DECISIONS 165 §4): the
driver mints it from `python3 tools/ledger.py`'s print, scored by
`ledger.py --count`, each row built red first against the original's
own function under `tools/emu/callfn.py` or a capture the row names,
and struck in the journal's words. **With the ledger empty it takes a
score that stands open on disk, named by a pass** (DECISIONS 166 §4): a
file the original has played that no state score has read, then the
packets' lines. The ledger's eighteen rows went in five landings, two
seats stood with nothing in the order, and the orders' own files had
never been scored on the twelve lines. **A script of several takes waits on each**
with `waitrun.sh`, which gives a launch 120 seconds to show its runner
(DECISIONS 153 §7: run1794's waiter exited before the runner existed,
and run1795 played beside it). **A lane that needs one take launches it
with `RON_LANE_WAIT=3600` and is served between a battery's takes; a
lane state that reads held parks no take** (DECISIONS 167 §5: item 4884's
takes held the lane seven hours, item 4887 waited and got it in two
minutes, and five landings after it parked a unit's photograph on
`held`). **A lane pinned by `RON_CAPTURE_LANE` waits too** (DECISIONS 170 §8:
item 4961's was refused at once at the profile's lock; the runner's pinned
path tries for as long as `RON_LANE_WAIT` says). **The solve is the
driver's at the minting** (170 §2): `python3 tools/adler_solve.py <rcx>
<take> <lines> <state>`, three seconds, its print pasted into the item; an
item whose print fits nothing, on a row with no ranges to its last state,
opens on its ranges take, and a one-byte fit on a line under 65,521 bytes
is a candidate the tool marks. Three landings of 2026-12-01 ended at a
first act, two of them asking for a take. **A row whose print and score disagree, or whose parting no reading
explains, asks its takes first** (DECISIONS 183 §2): `python3
tools/takes_agree.py --of <take>` reads it against every other take of its
file in a second; where two part, a third take decides, the battery's
`runs` names the take two agree with, and the odd take scores nothing
(row 130 of the twentieth: run2353 against run2359 and run2377).
**A take with no recording holds lane 1 and waits for it**
(DECISIONS 168 §6; parked 4903a: pool lane 2 starts another game from a
lobby line, and four photographs were of it; a recording carries its
own lobby and plays on either). **A battery is spent when a row
of it has a leaf test, and `held_out::SPENT` then holds it**: a guard reads
the tests' names, and the booking that lands a row's first leaf adds the
battery and writes `Parity:` (151 §2: the fifth stood off the list for
seven landings). **A take's end may run past the
first parting it is taken for** (DECISIONS 149 §2): the mask is what a
take reads while it runs, and a filed record keeps a twelfth of it.
**The states round a row's leaf are `print_ranges`' and its pin is
`repin_held.py`'s** (DECISIONS 160 §3; `docs/RECGAME.md` §15): no probe
test is carried from one landing to the next. Sixteen journals name the
range printer a landing cherry-picked from the landing before, pointed
at its row by hand and reverted before its gate; a row's item names the
example with its take and its states.

**A seat that finds no row takes the next battery's item first, and an
instrument's after it** (DECISIONS 172 §2, §4: on 2026-12-02 three seats
stood empty for twenty-four seat-hours beside a queued battery marked
`unseated, its shape Ramon's`, while one row's eight landings ran in a
line). A shape put to Ramon is his to change until the declaration's
commit and holds no seat; a guard reads the queue for it
(`a_free_seat_takes_the_successor`). An instrument is an item that reads
the original's answer over a whole domain with no game: a table swept on
a packet, a decision function's candidates on the packets, a measure of
our own walk. A row takes a freed seat ahead of an instrument's next
item, but for a leaf the instrument named with both sides' values.

**A lane's gate runs the tests its diff can move** (DECISIONS 197 §2,
198 §2: a lane's wait fell 52.8 → 40.9 minutes a landing). The gate reads
the branch, never the brief: `game_end::` where it takes a row whole,
edits `game_end.rs` or moves a row the original closes; `coverage::`
where it touches a path `rondata` is built from; the widenings and the
harness lobby's start where it moves the sim's source; the guard's debug
sim library where it touches `crates/sim`. An item whose diff touches no
crate is marked scoped. The booking gate runs what a lane left.
**A declared battery's games are taken and pinned by the pass that finds
them owed** (198 §3: `tools/battery_takes.sh`, `tools/pin_found.py`), and
an untaken declared row files no fixture request.
**A battery's declaration lands with its mint** (197 §4): the landing
that declares pins the wars, the files reach the shared archive in the
step that pushes the pin, and a declared battery whose wars read `None`
is red in its own lane. **A fidelity item names in its first act the
comparison that moves its row** (197 §6): three landings built scorers
from readings and moved no state.

### `docs/LOOP.md`, "Ratification, and the passes", as it stood on 2026-12-18

An Opus adjudication is acceptable under the marker discipline — append each
verdict as it is settled, and mark what cannot be settled `FABLE:` rather
than guess. **Ratification runs in batches, over what is marked**, rather
than gating every mechanic on its own pass: markers and code-changing
verdicts accumulate, and a pass takes the accrued set. How large a batch and
how often is deliberately not fixed yet; what is fixed is that a mechanic is
not blocked waiting for one, and that nothing marked is quietly dropped.

**A ratification pass is not a subagent: it is the session.** A fork of
the pass's own row, which inherits its context and runs on its model,
may carry the reading at the addresses, its rows appended to a file
outside the repo as each is settled and its model read from its
transcript (DECISIONS 162 §4). Its brief
is a **charter, not a checklist** — the verdicts and markers are the floor,
the mandate is what the earlier passes missed, and a pass fenced to the
floor can only ever agree with the framing that fenced it.

**An unattended pass has a fence.** It measures the tranche, ratifies the
marked rows, rules what the tranche's journals and its own record raise, strikes on its ledger each
ratified row the tranche built (a grep of each open row's site on the tip:
no lane's journal names a ledger, DECISIONS 163 §5; `python3
tools/ledger.py` lists the open rows, each listing range resolved to its
function, `tools/brief.py` puts them on a row lane's desk, and a test
holds the ledger's stated count to them, 165 §3: a lane spent a first
act and a landing on a term the ledger had held ratified for a day),
builds the loop's tools and guards, and rewrites the queue and the loop's
own clauses in this file — one commit a person can revert. Its first acts (the figures earlier passes
read are in `docs/audit/2026-11-09-loop-retired-clauses.md`, "Retired
2026-11-14: the pass's first acts, the figures"). **Acts 1, 2, 3, 7, 9,
10 and 11 are one script**, `zsh tools/pass_acts.sh <pass dir> "<the pass's
name>" [--clean-under GB]`, backgrounded, the open rows in `<pass
dir>/rows.tsv` and the summary in its `acts.log` (DECISIONS 166 §6: three
passes each wrote it in a job directory and lost it with the job), **and
it reads the draws battery's measure** (`battery_measure`, an ignored
test; DECISIONS 167 §3: its ninth game was read by no pass from the day
it was taken; a pin a landing moved turns it red there, exit 101, and
the pass re-pins it with the move's reason, 168 §3):

1. **The archives' compression, backgrounded** — `python3
   tools/archive_compress.py`, which splits, compresses one tree at a
   time and scans for a file left reading empty, never beside a gate or
   a take, **and never `afsctool` on both trees in one run** (DECISIONS
   77, 149 §1, 156 §6). **Nothing of the pass writes under
   either tree until it exits**, its own output included (DECISIONS 158
   §5; the tool refuses a run whose output is a file under its trees).
2. **The suite's re-timing beside it** — `python3 tools/suite_timings.py
   <install> --stale-only`, committed (DECISIONS 132 §6: 189 tests stood untimed and every lane
   gate ran them).
3. **The integration tree's debug profile cleaned beside it, when `df -g
   ~` reads under the last pass's figure** — `cargo clean --profile dev`
   (DECISIONS 104 §6).
4. **The lane rows a drain left idle reaped at the pass's start** —
   `ccc rm <ref>` on a merged row (Loop 3565) — **and the builder trees the reaped driver's lock
   held** — `python3 tools/reap_agents.py --yes` (seven on 2026-11-15; a
   lock that names a dead process is stale; a tree it refuses as `not in
HEAD` is read first, and its tip is pushed to its branch on origin before
the tree is removed, DECISIONS 151 §7).
5. **Its subagents' worktrees removed at their merge** — `git worktree
   remove`, before the pass's gate (Loop 3545: one locked by a live
   `claude bg-spare` refused a booking gate until a person removed it).
6. **Its table of the tranche's gates** — `python3 tools/gates.py
   ~/Library/Caches/attrition/gates --since <the last pass's gate log>`
   (DECISIONS 80; the logs left the job's temp dir on 2026-11-12) — **and
   of its lanes**, `python3 tools/tranche.py --base <the last pass's tip>`.
7. **Its rubric** — `python3 tools/rubric.py --record "<the pass>"`: the
   content view (ages held, unit types seen, source groups wholly backed)
   as a row in `docs/audit/rubric.tsv` and a table against the pass
   before, in the record beside the clock. The `--record` row, `census::RUBRIC_*` and
   the queue's `Rubric:` line are the pass's to re-pin from it and never a
   booking's (Ramon, the forty-ninth steer, DECISIONS 88), but for
   `RUBRIC_UNIT_TYPES_SEEN`, which the worker re-pins and the commander
   writes at the booking (DECISIONS 90). A test holds the
   territory's pins to its last row (178 §8).
8. **Its blind list's open rows scanned for references** —
   `tools/trace/report.py <exe> refs -` over `blind::NEVER` net of
   `RESIDUE` — **and the dead ratified by family, each row with the
   scan's reason**, because 115 of 192 open rows were out-of-line copies
   no capture could enter and three tranches had booked captures against
   the list without knowing it (Loop 3465, the fiftieth pass, DECISIONS
   89); a residue row is a claim no capture can break, and one the
   console's `!eval` or an `@` line can reach is struck, never restated
   on scope (Loop 3473). **It is run when the open count has moved since
   the last scan or an item books a capture against the list** (175 §6,
   191 §6).
9. **Its held-out rows scored by leaf** — `score_recording` on every
   row not whole, seconds each: a row whose ranges take is on disk names
   its leaves, a row that holds sums is solved first (`tools/adler_solve.py`:
   the line's two sums against our bytes name a one-byte change, a moved
   record or none; DECISIONS 167 §6) and prints the one take its parted lines
   ask for when the solve fits nothing, **and the pass takes it, at once where
   the row holds no ranges at its word and after act 10's walk where it holds
   some** (168 §11, 183 §4), **each take read against the row's others as it
   is filed** (`takes_agree.py --of`, 183 §2), one game at a time behind the
   compressor, each waited on and **filed in `docs/RUNS.md` by the pass**
   (191 §1; `tools/runs_section.py`, 192 §4), **through `zsh tools/pass_takes.sh <pass dir> --wait <seconds>`** (DECISIONS 175 §3: `takes.tsv` names each
   run, file, end frame and word; the record starts four states before the
   word, the original's own close is allowed, and **nothing is
   launched while `tools/gamelog/away.sh` reads a person at the console**,
   Ramon's rule of entry 174 §1, asked before every game; **a row whose
   score's take holds sums alone names its ranges take in `rows.tsv`'s
   fourth column**, which the print reads) (DECISIONS 160 §4: the game lane
   stands idle through a pass, and a row that opened on its take cost a
   lane a quarter of an hour of game before its first reading; **rows that
   part on one state and one set of lines take one take between them, the
   shortest game's first**, 169 §3: the ninth's rows 26, 86 and 106 parted
   on 1803, and the pass took the two the original ends by 3,884 and left
   the one that runs to 11,172; **a take's `--end-frame` is the game's own
   last state plus one, never the file's requested length**, 171 §4: the
   runner prices the frame it is given at 1.2 GB a thousand, so a game the
   original ends on 6,875 was refused as a take to 24,000, 59 GB wanted of
   53; **and a row that runs to 24,000 holds no ranges take while the disk
   reads under that**: its item opens on a packet at its first parting),
   **with
   the lines whole beside each first parting** (DECISIONS
   157 §2) **and the states each line agrees on** (164 §2: a first
   parting that is one leaf, its line agreeing again for thousands of
   states, is written into the item as that), and both are pasted into the items it books (DECISIONS 146 §2:
   two rows parted on one bit no item had named; 148 §3: five of eight
   leaves on disk had no item) — **and each battery's reach read off its
   line**, the states its games run before their first parting, which
   read 27, 53 and 88 % on three batteries as found (DECISIONS 147 §2,
   148 §2), **and its games whole as found by the age each lobby starts
   in** (`as_found_reads_by_start_age`; 169 §2: over the eighth and the
   ninth the first-age starts came 5 of 9 whole and the later-age starts
   0 of 7, and two records had read the two as one count). **The leaves are then read against each other, and against
   the table a fix would add a row to** (DECISIONS 152 §2, §3): two rows
   that name the same fields take one seat, and a leaf whose fix is a
   table row is booked as every row the games on disk ask of that table
   (the sample and row 43 named one pair of fields in two items; three
   landings each found one piece with no bay where a lister found eight);
   **a leaf whose fix moves one read from a cache to its source is
   booked with a lister of every such read on the path** (DECISIONS 162
   §3: row 93 took five landings and 27 states for one read at four
   sites), **over the whole crate and never the directories its item
   names** (163 §3: item 4797's lister was booked on three directories,
   the next landing found the same read in a fourth for 1,219 states,
   and sixteen reads stand unlisted, parked 4797a), **a function two landings have each built one term of is
   booked as a lister of the whole function** (165 §4: three terms of `get_cost` took five of a tranche's twenty
   row landings, two of them first acts), **and an item whose term a reading has named on disk with
   both sides' values seats ahead of the order** (162 §2: four such
   landings bought 11,754 of a tranche's 15,891 states, and the fourth
   term waited the tranche out at the order's end).
   **A new battery's walks get the print on `launch_point`'s fallback**
   (DECISIONS 153 §5: the sixth's fired eleven such pieces; the patch
   is `~/ron-data/lab-experiments/2026-11-22-pass-third/bay-probe.patch`,
   and its count is read beside the run's exit code, since two runs of
   it have printed zero for a reason that was not zero rounds).
   **The drift is re-pinned there** (DECISIONS 160 §3): the batteries'
   `held_out_games_score_as_pinned` under `--nocapture`, then
   `python3 tools/repin_held.py <log> --write`, so a drift line a lane's
   first score prints is its own build's (rows 93, 48 and 8 printed
   eighteen such lines through a tranche, and three lanes ran a mutation
   to show the lines were their base's).
10. **Its seam table** — `RON_SEAMS_DIR=<the pass's directory> zsh
   tools/check.sh test --release -p rondata --features seam-count --
   held_seams --test-threads 6`, about four minutes after its build:
   every seam hook each held-out walk enters, marked against the walk's
   first parting, and `python3 tools/seam_table.py <the pass's
   directory>` lists the hooks an open row enters and no whole row does,
   nearest its parting first (every battery is walked, and a guard reads the
   file for it: the eighth had no walk and the table read "0 open" over three
   open rows, 168 §11). A hook marked `=` or `<` on a parted row that no
   whole row also enters is pasted into that row's item with the
   note's own sentence, **and a hook marked `=` whatever the whole
   rows enter** (DECISIONS 155 §9: the seventh's row 88, a hook one
   whole row entered once), **a hook no whole row enters that an open row
   enters before its first parting is minted as an item of its own**
   (DECISIONS 157 §5), and the fallback's pin is re-pinned there. No
   gate builds the feature, so nothing holds this between passes
   (DECISIONS 154 §2).
11. **The disk against its budget** — `python3 tools/disk_inventory.py
   --check`, its rows in `acts.log`: what the project holds by class
   against `BUDGET`, the project's ceiling and the free floor (DECISIONS
   173 §3: four lanes and a gate took the volume to 12 GB on 2026-12-03,
   a row's take was refused for hours, and no tool summed what the
   project held). A row outside it is the pass's first ruling: what is
   regenerable it clears, a second copy it folds (`tools/archive_dedup.py`,
   in the script after the compressor and never beside it, 173 §2), and
   what is neither it books ahead of a row or puts to Ramon with the
   figure. **A ranges take starts at its word** (`--tracer-def
   RNG_FROM=<the word's state less four>`, every line kept, 173 §4): the
   sums agree on every state before a first parting, and a take from
   frame 0 wrote 2.7 GB for the 250 states past its word.
12. **The trace logs' freeze, last and alone** — `zsh tools/pass_freeze.sh
   <pass dir> <the drain gate's temp dir>` (DECISIONS 175 §6, 176 §5):
   the listing off that gate's lister rows and the draws measure's, then
   `freeze.py --logs`, which leaves a log changed inside 24 hours.
13. **The gate lane's branch settled** (DECISIONS 188 §2): merged, gated
   whole, read by one reader (the pass, where no code moves: 191 §3),
   pushed, its next opener written. **A branch
   that touches `tracer.c` is held to a take against a take**, one file
   before and after, the ranges compared less their addresses (190 §1);
   **a table a gate's list would move on is filed where a reader can
   open it** (190 §2); **the guards run on the merged tree before the
   reader is waited on** (193 §1: a lane's last commit, made after its
   last gate, cited a function no trace enters).

**A pass that may meet a line starts its machine work first and leaves
`STATE.md` in its directory** (195 §5).

**It never moves what is the user's**: the
roster, the worker count, the phase, the finish
line, the thesis, a hard constraint, or anything a decision entry
reserves. Those it writes as recommendations at the top of its record,
under "For Ramon", in twelve lines or fewer, with the tranche's landings
a day, its list price and what the pass changed, and it sends one push
notification saying the record is there. **Three things reach the user at
once, from the commander or the pass**: the kill rule tripped, a
permission-shaped block, and a booking gate still red after its second
commit. The user's silence is consent to nothing on the fenced list.

**A pass that designs a render step looks first**: it draws the client's
still at each photograph's camera (`client --frame N --still`) and sets it
beside the photograph before it reads a score (DECISIONS 127: washed
figures and bare trees under rows that read whole). **It uploads
the pairs it drew** (DECISIONS 140 §6): one folder, `share <dir>
attrition/pass-<date>/`, the link in the record's "For Ramon". No lane uploads, and nothing of it enters the repo. **A pass that
names the client's word draws the binary's own stills with a selection,
through `zsh tools/pass_look.sh <pass dir> --upload attrition/pass-<date>/`**
(DECISIONS 190 §5): they carry the HUD the window's draw composes (164 §3:
three passes wrote that `--still` drew no HUD, and the draw a person gets
had the debug lines and the plain HUD's boxes over the art under rows that
read whole), **and more than the selection the photograph holds**: the
capital, a Citizen, a military unit, a box of several and a building that
is not the capital (166 §5: two passes drew the capital alone, while a
Citizen's selection laid the plain HUD's rows over the minimap).

Launch a fan-out in waves, not whole; readers write to durable storage from
their first finding; verify which model actually ran from the transcript,
never from the spawn parameter. Rationale in `docs/DECISIONS.md` entries 22
and 23; the operating checklist in `docs/audit/README.md`.

### `docs/LOOP.md`, its preamble, as it stood on 2026-12-18

The loop's machinery: the driver, the roster, the brief, the worker's
landing, the chain, and the passes. **Read by the driver; a worker reads
`CLAUDE.md` and its brief.** Amended in place. The seventy-sixth pass
(2026-11-09, `docs/DECISIONS.md` entry 116) made one driver of the commander
and the steer and moved the clauses that retired with them, whole, to
`docs/audit/2026-11-09-loop-retired-clauses.md`. **"The commander" in a
clause below is the driver.**

## Retired 2026-12-18: the queue's lanes line

Moved whole from `docs/QUEUE.md`, "The queue", by the night row
`night-docs` (Fable 5.2, 2026-12-18, off `6125ab724`). The line was 8,791
bytes on one line, because that section of the queue is pinned in lines
(`docs_guard`'s `QUEUE_SECTIONS`) and a clause added to it could only
lengthen the line. The queue keeps its seating sentence, which is state.
Every other clause is below as it stood, and this table says where each
one lives now. "LOOP" is `docs/LOOP.md` as rewritten the same night.

| clause (its decision) | what it is | where it lives now |
|---|---|---|
| the citation list, DECISIONS 132 §9 to 198 §7 | an index of 62 entries | here; each live clause in LOOP carries its own number |
| the seating (198 §6) | state | `docs/QUEUE.md`, the lanes line |
| a lane's gate runs the tests its diff can move (197 §2, 198 §2) | held by `tools/release_gate.py`, which reads the branch and prints what it kept | LOOP, "The chain", what a gate does by itself |
| a declared battery's games are the pass's to take (198 §3) | rule in force | LOOP, "The lanes", the batteries |
| a battery's declaration lands with its mint (197 §4) | rule in force; a `None` war is red in its lane | LOOP, "The lanes", the batteries |
| Neon ended, sound is the loop's (196 §1) | state | `docs/QUEUE.md`, "Direct branch handoff" |
| a tranche stops at the backstop (193 §6) | held by `tools/brief.py` and `tools/gate_run.sh` (exit 93) | LOOP, "The driver", supply calls the pass |
| a lone range carries ours' name and uid (193 §4) | rule in force; LOOP did not carry it | LOOP, "The lanes", a row's item |
| a take's section is `runs_section.py`'s (192 §4) | rule in force; LOOP carried it for the pass alone | LOOP, "The lanes", takes |
| a client item's section is its pool's stub (192 §3) | held by `a_track_s_stub_pool_holds_two_unassigned_sections` | LOOP, "The chain", what a brief reserves |
| a run the queue names is a filed run (191 §1) | held by `tools/queueledger.py` | LOOP, "The lanes", takes |
| a recording's state take plays fast (189 §1) | the runner's default; `--pace real` is the rule | LOOP, "The lanes", takes |
| a booking gate is tier 1 (189 §2) | held by `tools/gate_run.sh --scope last` | LOOP, "The chain", step 5 |
| a client item books a row of `docs/PLAY.md`; one owner of `main.rs` (189 §4) | rule in force; `the_play_list_is_as_pinned` holds the count | LOOP, "The lanes", the seats |
| a battery's takes two at a time; `RON_IGNORE_BROKEN_REPLAY` (188 §4, §5) | held by `tools/battery_takes.sh` | LOOP, "The lanes", the batteries |
| a row's section is the pool's (184 §5) | held by the stub-pool guard | LOOP, "The chain", what a brief reserves |
| a row whose print and score disagree asks `takes_agree.py` (183 §2) | rule in force | LOOP, "The lanes", a row's item |
| a row's item is marked scoped (181 §2) | `tools/brief.py` names the filters; the mark is the driver's | LOOP, "The chain", what a gate does by itself |
| a built example runs as `check.sh probe` (181 §3) | rule in force; the frame says it to a lane | LOOP, "The chain" |
| a row that shares its seat's leaf takes that seat (179 §5) | rule in force; LOOP did not carry it | LOOP, "The lanes", the seats |
| the push is `handover.py push` (177 §5) | held by the tool, which refuses a red log | LOOP, "The chain", step 6 |
| a seat that finds no row takes the next battery's item (172 §2, §4) | held by `a_free_seat_takes_the_successor` | LOOP, "The lanes", the seats |
| **a row of the eleventh is minted from its pinning's print; `docs/RECGAME.md` §20.1 on; the eleventh joins `SPENT` at its first leaf (170 §2 to §4)** | **dead**: the eleventh is closed (`Parity held out, closed:`) | here; the general rules (the solve at the minting, `SPENT` at the first leaf) are LOOP's |
| a booking gate is `gate_run.sh … --scope last` (168 §5) | held by the tool (exit 91) | LOOP, "The chain", step 5 |
| a take with no recording holds lane 1 (168 §6) | rule in force | LOOP, "The lanes", takes |
| `RON_LANE_WAIT=3600`; a lane that reads held parks no take (167 §5) | rule in force | LOOP, "The lanes", takes |
| a row that holds sums opens on `adler_solve.py`; the solve the driver's (167 §6, 170 §2) | rule in force | LOOP, "The lanes", a row's item |
| **a file 4884's line leaves open, and a row the eighth does, is an item the commander mints** | **dead**: `Orders parity:` reads 28 of 28 and the eighth is closed | here |
| an item whose term an instrument named seats ahead; a lister crate-wide (157 §5, 162 §2, §3, 163 §3) | rule in force | LOOP, "The lanes", the seats and a row's item |
| the unseated stand in the seats' order (157 §2, 163 §2) | held by `the_handoff_s_unseated_rows_stand_in_the_seats_order` | LOOP, "The lanes", the seats |
| a row a lane's rule moved is the lane's to pin (161 §2) | rule in force; the frame says it to a lane | LOOP, "The worker's landing" |
| a row's take runs to its last state and is taken once (158 §2) | rule in force | LOOP, "The lanes", takes |
| **rows 93 and 133 hold their takes, rows 53 and 88 run1847 and run1846; the sample holds run1844 (160 §4)** | **dead**: those rows' batteries are closed and the sample is whole | here |
| the stop counts builds (157 §3) | rule in force | LOOP, "The lanes", the stop rule |
| a script of several takes waits on each (153 §7) | rule in force; `battery_takes.sh` and `pass_takes.sh` do it | LOOP, "The lanes", takes |
| **`docs/RECGAME.md` §12 at its ceiling; a fifth row's cell, a sixth row's heading in §13 (154 §6)** | **dead**: the fifth and sixth batteries are closed; the ceiling is `docs_guard`'s | here |
| the driver's note names `seams.py --field` (153 §9); the states round a leaf are `print_ranges`' (160 §3) | `tools/brief.py` prints the first; the second is a rule in force | LOOP, "The lanes", a row's item |
| **the sample's stop reads the `Parity:` line's first parting (151 §1)** | **dead** while the sample is whole | here, and in LOOP's lanes as it stood |
| the disk read 142 GB at the pass (173 §3, 186 §2, 187 §2) | a figure of a pass gone; `tools/disk_inventory.py --check` reads it | LOOP, "The lanes", takes (the floor) |
| a ranges take starts at its word, its lines, its close, where a record ends (173 §4, 175 §3, 180 §7, 182 §7); the runner's refusal (159 §2) | rule in force; `pass_takes.sh` holds it for the pass | LOOP, "The lanes", takes |
| no capture while Ramon is at the machine: `away.sh` (175 §3) | rule in force, Ramon's (174 §1); LOOP carried it for the pass alone | LOOP, "The lanes", takes, first |

The line, whole:

**The lanes** (DECISIONS 132 §9, 134 §2, §10, §11, 138 §1 to §4, 139 §1 to §3, 140 §1, §2, 141, 142 §3 to §7, 143 §3 to §6, 144 §2 to §5, 145 §3 to §5, 146 §3, 147 §3, 148 §3, 149 §2, 151 §5, 152 §1 to §4, 153 §2 to §10, 154 §1 to §10, 155 §1 to §8, 156 §1 to §8, 157 §1 to §9, 158 §1 to §9, 159 §1 to §8, 160 §1 to §9, 161 §2, §4, §5, §8, 162 §2, §3, §6, §8, 163 §2 to §5, 164 §2, §3, §6, 165 §2 to §5, 166 §2 to §5, 167 §3 to §6, 168 §4 to §7, 169 §3 to §6, 170 §2 to §5, 171 §2 to §7, 172 §2 to §4, 173 §3, §4, 175 §3, §5, §7, 176 §2 to §7, 177 §2 to §8, 178 §2 to §6, 179 §3 to §5, 180 §2 to §8, 181 §2 to §6, 182 §2 to §7, 183 §2 to §6, 184 §3 to §6, 188 §3 to §5, 189 §1 to §5, 191 §1, §4, §5, 192 §2 to §5, 193 §4, §5, 195 §3, 196 §1 to §4, 197 §2 to §6, 198 §2 to §7): the pass of 2026-12-18, second, seats four of five: 5381 (row 129) and 5382 (row 29) the two parity seats, 5378 (row 22's start) the first a landing frees; 5379 (P21) the client's first seat and `main.rs`; 5384 (F15) the client's second; the fifth seat, the gate lane's, stands empty with no item, Ramon's (198 §6); a freed parity seat takes its row's next word while the column moves, then the thirty-third's open rows, nearest whole first, and the thirty-fourth (5383) when fewer rows stand open than parity seats; a freed client seat takes the play list's next open row, then a row of `docs/CLIENT_FIDELITY.md` Astra does not hold. **A lane's gate runs the tests its diff can move** (197 §2, 198 §2): the gate reads the branch for `game_end::`, `coverage::` and the harness lobby's start, and a brief names none of them. **A declared battery's games are the pass's to take where a drain finds them owed** (198 §3). **A battery's declaration lands with its mint** (197 §4). **Neon ended on Ramon's word of 2026-12-18 and sound is the loop's** (196 §1): P28 is 5342's and `crates/client/src/audio.rs` its file. **A tranche stops at the backstop, twenty landings, or where supply calls the pass** (193 §6): the seventh landing was one opener's arithmetic, copied by four. **A lone range in a row's print carries ours' name for it and its uid** (193 §4): a record one side alone holds is read by that note before it is called a unit made or a unit lost. **A take's section is `python3 tools/runs_section.py`'s, every run of a battery in one call** (192 §4). **A client item's section is its pool's stub in `docs/CLIENT_INPUT.md`**, assigned in the queue's words as a row's is (192 §3). **A run the queue names is a filed run** (191 §1): whoever takes a run files it, a pass as a lane, and a run not yet taken is said so where it is named (`run2509 reserved`). **A recording's state take plays fast** (189 §1): the runner's own default, `--pace real` the take as it was; a photograph, a card probe and a render probe name it. **A booking gate is tier 1** (189 §2): `gate_run.sh … --scope last` leaves the closed batteries' score tests to the drain's whole gate, and a row's lane names its own row's test, one row a test. **A client item books a row of `docs/PLAY.md`** (189 §4): held by a test seen red on the fault the row names, the mutation and its red quoted in the journal, `play::PLAY_ROWS` and the `Play:` line moved with it; one owner of `crates/client/src/main.rs` at a time, the second seat's lane updating on the first's landing. **A battery's takes, each a recording, run two at a time on the pool, `lanes.py`'s rates quoted in the journal; a take with no recording holds lane 1 alone** (188 §5); **a fighting battery's takes carry `RON_IGNORE_BROKEN_REPLAY`** (188 §4, item 5273). **A row's section is the pool's** (184 §5): its item names its stub in `docs/RECGAME.md`, the brief passes it as `--section`, and a row's next word takes the lowest unassigned stub. **A row whose print and score disagree asks `python3 tools/takes_agree.py --of <take>` before a reading** (183 §2). **A row's item is marked scoped and its brief names its own filters** (181 §2): the driver passes no `--tests` for a row and mints a row's next word scoped; at the second booking gate of a tranche red on a test a whole mark would have run in the lane, it writes the open rows' marks back to whole. **A built example runs as `zsh tools/check.sh probe <name> …`, one slot** (181 §3). **A row that shares its seat's leaf takes that seat next and opens on its score on the seat's tree** (179 §5). **The push is `python3 tools/handover.py push <the gate's log>`, never a bare `git push`** (177 §5). **A seat that finds no row takes the next battery's item first and an instrument's after it, and a row takes a freed seat ahead of an instrument's next item** (172 §2, §4). **A row of the eleventh is minted from its pinning's print with its solve pasted, the driver's three seconds, when all eight are pinned** (170 §2, §4), **writes under its own heading, `docs/RECGAME.md` §20.1 on, and the eleventh joins `SPENT` at its first leaf** (170 §3). **A booking gate is `zsh tools/gate_run.sh <sha> <log> --scope last`** (168 §5): the commit the last green gate ran on, never the pass's. **A take with no recording holds lane 1** (168 §6; parked 4903a). **A lane that needs one take launches it with `RON_LANE_WAIT=3600` and is served between a battery's takes; a lane that reads held parks no take** (167 §5), **and a row that holds sums opens on `tools/adler_solve.py` before a ranges take is booked** (167 §6), **the solve the driver's at the minting** (170 §2). A file 4884's line leaves open, and a row the eighth does, is an item the commander mints from the score's print, nearest whole first. **An item whose term a reading or an instrument named on disk seats ahead of the order** (157 §5, 162 §2), and a leaf whose fix moves one read from a cache to its source opens on a lister of every such read, crate-wide (162 §3, 163 §3). **The unseated stand below in the order a freed seat takes them, a game one line from whole first and then the fewest states short of its end, and a guard holds the file to it** (`the_handoff_s_unseated_rows_stand_in_the_seats_order`; 157 §2, 163 §2): a booking that moves a row's first parting, or leaves it one line from whole, moves its paragraph. A row's seat is refilled with the row's next word while its column moves. **A row a lane's rule moved is the lane's to pin** (161 §2): `tools/repin_held.py <log> --row N --write` for each row its score test prints as moved; a lane refused that lands on that red alone and names it, and the driver re-pins on the merged tree before the booking gate. **A row's take runs to its last state and is taken once** (158 §2): no item books a take for a row that holds one, and every open row holds its own: rows 93 and 133 theirs, rows 53 and 88 run1847 and run1846 (160 §4); the sample holds run1844 to 19,001. A row that holds sums at a pass is taken by the pass. **The stop counts builds** (157 §3): a landing that ends at its first act under 134 §9 and names a term with both sides' values is not one of the two, the item after it builds before it reads, and three landings running with no build end the line. An item an instrument names later is minted ahead of the order when a row enters its hook before its first parting or within 100 states past it (157 §5). A script of several takes waits on each with `waitrun.sh` (153 §7). `docs/RECGAME.md` §12 stands at its ceiling: a fifth row's landing changes its row's cell there and writes its leaf in `docs/RUNS.md` and its journal; a sixth row's goes under its own row's heading in §13 (13.1 to 13.5) and touches nothing above them (154 §6). The driver's note names `seams.py --field` with the leaf's own field (153 §9); the states round a leaf are `print_ranges`' and no probe test is carried from another landing (160 §3). The sample's stop reads the `Parity:` line's first parting and its draw word, never the games' count (151 §1). The disk read 142 GB at the pass against a floor of 100, the archives 126 GiB against a row of 140 (173 §3, 186 §2, 187 §2); a ranges take starts at its word, keeps every line to 12,000 states and the first parting's lines and the next two to part past that, and allows the original's own close (`RNG_FROM=<state − 4>`, `RNG_MASK=0xfff` or the three lines' mask, `--allow-early-end`; 173 §4, 175 §3, 180 §7), a record ends at the tracer's 20 GiB, 4,400 to 5,300 states of an eight-seat game on the Huge map, and a row's item names where its take ends (182 §7), the runner refuses one whose raw peak would leave under 30 GB (159 §2), and no capture is launched while Ramon is at the machine: a lane asks `zsh tools/gamelog/away.sh` first, and waits or parks its take on exit 1 (175 §3).

## Retired 2026-12-18: the queue's maintenance notes

"How to maintain this file", the last section of `docs/QUEUE.md`, as it
stood (3,248 bytes, 34 lines by `docs_guard`'s count). The queue keeps
the end-of-session rule, the opener's rule and the floors' list, which two
guards read. Four bullets left because another file is their home: a
residue item's booking (`docs/METHOD.md`, "Booking an item"; DECISIONS 42),
where a finding parks (`docs/LOOP.md`, "The chain"; DECISIONS 125), a
worker never editing the queue (`CLAUDE.md`; `docs/LOOP.md`, "The worker's
landing"), and the gate's line (`docs/LOOP.md`, "The chain", step 5;
DECISIONS 72, 132 §5, 135 §3).

- **End of session:** rewrite "Where things stand" from scratch, headline first and whether it moved; delete
  finished items — their story is in `docs/journal/`. Shorten only what you touch; never widen a line to beat a count.
- **A residue item is booked by its frame and its draw delta** (DECISIONS 42); a mechanism in its title is the previous
  item's hypothesis, not a build order, and an absence it cites ("ours has no X") names the probe that showed it (Loop 2704).
- **A finding parks by default, in its item's journal** (`## Parked`, `- **<item><letter>. title**`; DECISIONS 125): what names no
  score is written there; this file takes only what names a headline's frame, a floor, or
  a takes-chain to one; **a worker parks what names the headline's frame
  and the commander books it at the merge.** (The two never-empty slots of
  DECISIONS 41 went with the milestone, DECISIONS 133 §7.)
- **A worker never books a number and never edits this file or
  `docs/JOURNAL.md`.** It reports; the commander books and writes these
  lines; the story is `docs/journal/<date>-item-<N>.md`. **A pinned
  constant is the worker's to re-pin; the line is the commander's**, and
  so are `census::SIMULATION_BACKED` and `SIMULATION_PORT_BACKED`, re-pinned at booking (Loop 2367, 3093).
  The chain — merge, book, spawn, gate, push, reap — is `docs/LOOP.md`'s.
- **The opener names no item between passes**: mid-tranche it reads "continue the tranche", and the lanes line
  under "The queue" says what is out and what each lane takes next; a booking rewrites that line, not the opener
  (DECISIONS 133 §7: the last opener sent a fresh session to cut builders on four landed steps).
- **The floors and these lines move together** — `FLOORS`, `LONG_WORD_*`,
  `GOLDEN_WORD_*`, `ENDPOINTS`, `AI_WORDS` with `Scoreboard:`, `Long captures:`,
  `Golden:` (`<name> closed`, or `every chapter closed` first), `Endpoint <frame>:`,
  `Second pair:`, `Third map:`, `Census:`, `Blind:`, `Rubric:` (the worker re-pins `RUBRIC_UNIT_TYPES_SEEN`, the commander writes it; DECISIONS 90),
  `Melee:` (`… of <length> <n> off`, pinned by `*_MELEE_CLOSING_OFF`, Loop 3842), `Parity:` (`sample::SAMPLE_LINES`), `Parity held out:` (`held_out::SCORES`) and `lower map first — <map>` — read
  literally and **never wrapped**, or the count guard matches this line
  instead (twice, 09-19). **A line whose every pinned row is whole may take the closed form the ten lines above use**
  (the words, then the count of its rows; `, 0 off` after it on `Melee:`); the guards take it only while every row is whole, and a named regression asks
  for the rows written out again (DECISIONS 133 §6). The length guard counts every line to the next `## `.
- **The gate is `zsh tools/gate_run.sh <sha> <log> [--scope last]`** (DECISIONS 72, 135 §3: never the bare
  `release_gate.py`, which refuses a session), to its log — ending `Gate steps:`, `Admission wait:`, `Host load:`, `Rows:`,
  `Driver:` and `gate exit <code>`; **whole (no `--scope`) at a pass** (DECISIONS 132 §5); **a worker's takes
  `--lane --tests --test-threads 4`** (the brief's, 1623), runs its filters and the paperwork (132 §6), and quotes
  `Lane verdict:` (969).

## Retired 2026-12-18, the night: the roster's pilot

Two clauses of `docs/LOOP.md`, "The driver", as the night row `night-docs`
left them for the pass to rule (its report's §7, 1), amended by the night's
`steer` (`docs/DECISIONS.md` entry 199 §2). The milestone closed on
2026-11-18 (entry 143 §1) and `docs/TRACKS.md`'s "The workers" names five
seats and no chain builder. As they stood:

> - **The chain** (start, checksum, orders and save on one lobby, to the
>   milestone `docs/TRACKS.md` names) is the driver's own, built by
>   in-session builders whose model is the driver's call for each step: Opus
>   5.5 for a mechanical build, Fable 5.2 where the step is design. This is
>   the pilot, judged by the chain's milestones landing with every floor
>   held, and by points of the weekly window a milestone.

> **One kill rule rides with the pilot, and a soft stop with the week**
> (DECISIONS 121). The rule: a floor that falls with no named regression and
> is pushed. On it the chain goes to an Opus lane under the frame, and Ramon
> is told at once.

## Retired 2026-12-24: the queue's lanes line, its standing clauses

*The pass of 2026-12-24 minted twelve items and the queue's section stood 1,347 bytes over its bound. These clauses of the lanes line are each held in `docs/LOOP.md` ("The lanes", "The chain", "The driver") or by the handoff paragraph below the queue, and left the line as they stood:*

> **The lanes** (who is seated and what a freed seat takes; the standing rules are `docs/LOOP.md`, "The lanes" and "The chain"; this line as it stood to 2026-12-18, forty-one clauses with their decisions' numbers, is `docs/audit/2026-11-09-loop-retired-clauses.md`, "Retired 2026-12-18: the queue's lanes line"): **no lane is out: the pass of 2026-12-24 minted twelve and the queue is at its eighteen.** The parity seats take the fortieth's leaves, 5609 to 5614 in order (the first to land adds the battery to `SPENT`), then 5567, 5615, 5616, 5574, 5580 and 5597; the client's take 5617, 5618, 5619 and 5620, then 5592 and 5524. Ten more are drafted and unminted (the record, "Drafted, unminted"), the forty-first's declaration first of them. **The capture lane is up and a row's item may take**; a stall before the window is sampled before it is relaunched (`docs/ORACLE.md`). `brief.py` reads the week and composes no brief at or past the day's line; **a booking is `book.py --message`, which makes the commit** (DECISIONS 209 §5); a drain's last act is `handover.py push <log> --then steer --opener-file <file>` (DECISIONS 208 §1). **Neon's and Astra's branches are settled** (DECISIONS 210 §1); each goes out again on Ramon's pasted line, on its own branch and on no seat's files (the handoff paragraph below). **A fidelity item strikes ledger rows and leaves its row's state to the pass** (DECISIONS 206 §3). **Before a merge the driver asks `python3 tools/gates.py ~/Library/Caches/attrition/gates --ungated`** (DECISIONS 202 §5), **before a booking `python3 tools/book.py --check`** (203 §5), **and at each gate it reads `Host creations:`: `STORM` or `RESTART` goes to Ramon at once** (206 §2). **A fix-after stands in an item, never on this line** (206 §5). The fifth seat, the gate lane's, stands empty with no item, Ramon's (DECISIONS 198 §6). **A lane's row is reaped by `python3 tools/handover.py rm <ref> <the gate's log>`** (DECISIONS 201 §6).
