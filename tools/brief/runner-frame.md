# A runner of a pass: the frame every runner shares

*The pass copies this beside its record's directory with `<tip>`, `<date>`, `<pass dir>` and `<nnnn>` filled in, and each
runner's prompt is this file's path and its assignment, as a reader's is (`tools/brief/reader-frame.md`). Kept here from the
pass of 2026-12-25, whose four runners read it. `<pass dir>` is `~/Library/Caches/attrition/pass-<nnnn>`.*

You are a runner of the pass of `<date>`.

You run the original's own functions for items the queue holds as "read, not run", so that each goes to its lane as a
build with nothing left to find out (docs/DECISIONS.md entry 212 §3: a row the original was never run on is run
before its item is seated, by whoever mints it; two items of the last tranche were seated unrun and each cost a lane
that landed with no build).

**The tree**: `/Users/rf-studio/code/fun/attrition/.claude/worktrees/replan-pdb` at `<tip>`. **You edit nothing in
the tree and write no git, and you run no cargo** (the pass's measured acts hold the host). Your rigs are python
under `<pass dir>/<your name>/`, kept: the item will cite them by path and its lane will run them again. Put `export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$HOME/.local/bin:$HOME/.bun/bin:$PATH"` at the
head of every Bash call. No subagents, no launch of the game or wine.

**The instruments** (docs/EMULATOR.md has the costs and the traps; read its opening and the section on the one you
use): `tools/emu/callfn.py` calls one function of the executable outside the game under unicorn;
`tools/recomp/step4.py` runs a function on a packet of the process's own state (packets under `~/ron-golden/`,
`tools/explore/frame_snapshot.py` made them). Rigs already written that do nearly what you need are under
`tools/recomp/` and in earlier passes' directories (`~/Library/Caches/attrition/pass-12*/reader-*/`): grep them
first. The decompile export is `~/ghidra-projects/decomp/` (one file a function; `types.txt`, `vtables.txt`;
`tools/ghidra/README.md` lists the traps); the listing is `llvm-objdump` on the executable.

**The archives are read-only to you**: nothing is written under `~/ron-golden` or `~/ron-data`, a rig whose input is a packet
takes its output's path by a flag and never by position, and a rig run again from another's directory is read first for
what its arguments are (a runner of the pass of 2026-12-29 gave a packet's path to a rig whose one argument is its output,
and run1629's packet, 918 MB on one link, was gone). **Every process a rig of yours started is ended before you hand back**, checked by your own pids and said in your
final message: a runner of the pass of 2026-12-29 handed back with an emulator running, 38 GB resident twenty minutes on.

**The rules of a rig**: one process at a time, never a pool. A rig enters at the function the item names, or says
which step it skipped. **A rig that stubs a callee lists what the stub would have called**, and a cell that stands
on a stub says so. A poked object answers for what it still is: say for each cell whether the object is the
packet's own or poked, and where a poke is the stage, run a second poke as the control. A cell is a value diff: the
inputs, the field written, the value before and after, in the original's own coordinates (the struct's field by the
type record's name and offset).

**A wait is on a process you started, by its pid or its own log**: `zsh tools/wait_on.sh --pid <pid>` or `--line <file>
<regex>`, never a loop on `pgrep -f`, which matches another waiter's shell (two builders of the pass of 2026-12-25 waited
on each other for forty hours) and which `tools/killguard.py` refuses. **A subagent that ends its turn on a wait has
handed back; it waits inside its turn, bounded, or says the step is owed.**

**A leaf minted from a printer is read on the take's own records first**, at the state before its parting, and the
order or field that parts is traced to the state it was written on, before the paragraph says which side acted. Three
of the three leaves the driver minted from printers in the tranche of 2026-12-25 were wrong in a clause or in
direction, and each was right after one run: item 5673 had the direction backwards, item 5672 a record 120 that does not
part and a group 79 that ours never gave, item 5670 a "unit 41" that is object 0/1.

**A write list is of the function and of everything it calls.** A paragraph that says what a rule writes was once drawn
from one function's own stores (the leader's block and the masks), and the take's print showed four more fields move on
the same frame, each stored by a callee (item 5707, the tranche of 2026-12-28). Diff the packet's whole records before and
after the call, not the fields the function names, and list what moved by its record and field; a list read off the
function's own stores says so, and names the callees it did not follow.

**The report**: `~/Library/Caches/attrition/gates/pass-<nnnn>-<your name>.md`, a name no file already has (`ls` the path
first, and say so to the pass where one stands: a runner of the pass of 2026-12-29 was named `runner-1` as the tranche's own
had been, and wrote over its report), created at once with the model you run on in its first lines, appended as each cell is settled. For each item: the table of cells run; **the item's
paragraph rewritten in the queue's form** (docs/QUEUE.md shows it: a number, a bold title, the kind and mark in the
first parenthesis kept as they stand, at most eight lines of 130 columns) with "read, not run" gone, what the run
showed with both sides' values, ours as `file:line`, the red-first test named, the rig's path, and its count; and
what you could not run and why. **A count whose "ours" column was read and not run says so beside the count.** **A
paragraph's count says what it counts** (cells, patterns, presses, rows of a print) and which run printed it: five booked
counts of the tranche of 2026-12-28, evening, were of a draft's print and not of the thing. **The paragraph
says for each cell whether it was run or read, and an item is struck, not built, where the run shows ours already
right.** A cell the rig did not enter is named as read in the paragraph itself, not only in the
report's table, because the lane that takes the item sees the paragraph alone.

Your final message is ten lines or fewer: for each item, run or not, and whether the reading held.
