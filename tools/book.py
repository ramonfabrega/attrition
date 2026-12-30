#!/usr/bin/env python3
"""book.py — a booking's edit to `docs/QUEUE.md`: one item leaves, its
successors stand where they are told, a scoreboard line's words change, and
no other item's paragraph moves by a byte.

    python3 tools/book.py 4728 --with next.md --after 4693 \\
        --line '4288 whole 3690 whole now' '4288 whole 3739 whole now' \\
        --message 'Book 4728: row 133 to 3739' --message 'Co-Authored-By: …'
    python3 tools/book.py 4690 4691 -m 'Book 4690 and 4691: …'   # they leave, nothing takes their place
    python3 tools/book.py 4728 --with next.md --dry-run

`next.md` holds the successors as the queue will carry them: one paragraph
an item, each opening `NNNN. **`. With neither `--after` nor `--before` they
stand where the item that left stood. `--line OLD NEW` replaces words that
stand exactly once in the file; it is how the `Parity held out:` lines, the
lanes line and the opener are moved, and it may be given any number of
times.

An item is its head line to the next blank line, whatever its sentences
say. The driver of 2026-11-26 booked each landing with a script of its own,
and one matched an item's end by its stop sentence: the sentence was wrapped
across two lines in that item and stood whole in the next, so the next item
left with it (`33bd00cb7` put it back; `queueledger.py` named it at the
gate's pins step, thirteen minutes later). So this checks what that script
could not: after the edit the queue holds the items it held, less the one
that left, plus the successors, and every other item reads byte for byte as
it did. Anything else is refused, exit 2, with nothing written.

**And it refuses what the paperwork guards would refuse after the
commit** (the pass of 2026-12-28). The tranche of 2026-12-20 booked three
queues the guards caught only after the booking commit, each a red gate or
a fix-forward commit: item 5449 minted at ten lines (`ec15b46e0`), the
`Checksum:` line's packets left at 193 when run2822's packet took the
census to 194 (the same commit), and the lanes line grown past "The
queue"'s byte ceiling by booking parentheticals (`ddc65a9b5`). So before
it writes, the queue it would write is held to:

- `docs_guard.rs`' `ITEM_LINES` and `OPEN_ITEMS` (`the_queue_caps_items_not_lines`),
  by that guard's own reading of an item;
- its `QUEUE_SECTION_BYTES` (`a_queue_section_is_bounded_in_bytes`), each
  section's bytes outside its items, the section's longest line named;
- its `SECTION_CEILING` (`a_section_over_the_ceiling_may_not_grow`), each
  section whole, its items in: the bound that binds. A copy of that test's
  rule, its constants the Rust's (the pass of 2026-12-27: `f484b06dc` wrote
  "The queue" at 16,007 bytes of 16,000 and gate-5670 went red on it);
- each scoreboard line in `SCORE_LINES` against the constants its Rust
  guard renders it from (`rondata::diff::floors`' `checksum_line`,
  `structure_line`, `renderer_line`, `start_line`, `lobby_line`): a lane
  that re-pins one leaves the booking a `--line` to write, and the refusal
  prints it.

**And it runs four more guards' own readings** (pass 1229, of 2026-12-21).
The tranche of 2026-12-21 committed four slips a guard caught after the
booking, two of them a 20-minute red gate each: book 5425 minted rows 1169
and 1059 with no merge pin (`62368cc8f`), entry 204 went into
`docs/DECISIONS.md` with no index row (`07c2b9b63`), item 5458 said "the
original's capture" outside backticks (`954f82b99`), and item 5464 named
ours' `Unit::open` as the export's (`873445d6a`). So it also holds:

- `test_release_gate.py`'s `test_every_open_row_in_the_queue_is_a_merge_pin`:
  `release_gate.open_row_pins`, compiled from the tree's own source, reads
  the open rows, and each one's score test stands in `MERGE_PINS` (the
  tree's tuple, evaluated); the refusal names the item, the row and the pin,
  and the other way a pin whose row no item holds open;
- `docs_guard.rs`' `every_decision_has_an_index_row` on the tree's
  `docs/DECISIONS.md`, the index heading, the row's separator and the
  statuses read from the guard's literals;
- its `a_capture_booked_on_a_map_cites_the_window_the_disk_holds`, by
  `books_a_capture` and `booked_frame` ported: the words, the maps and their
  styles, the ledger's path and its floor of windows read from the guard's
  body, `tools/gamelog/captures.txt` read through the tree;
- its `a_function_a_booking_names_is_in_the_export`, by `unknown_functions`
  and `strip_templates` ported, `OUR_TYPE` and the index's path read from
  the guard; where the export is not on the machine it says so on every run
  and refuses nothing, as the guard skips.

**And every scoreboard line it can render from source, and the runs**
(pass 1230, of 2026-12-21). The same tranche committed two more slips
these let by: the lanes line named "run2841 to run2848 reserved", which
leaves run2841 named as made with no section in `docs/RUNS.md`
(`ae8ee6582` mended it after the booking gate's pins step), and book 5479
moved the `Census:` line's port to 748 and left its layout at 711 over a
merged tree's 710 (`e893e8bb2`, after a whole red booking gate). So it
also holds:

- `queueledger.py`'s run rule, by its own `named_runs` and `unfiled_runs`
  compiled from the tree's source against the tree's `docs/RUNS.md`;
- the `Census:`, `Client fidelity:` (one line, and `COUNTS` against
  `docs/CLIENT_FIDELITY.md`'s table, `fidelity_inventory_matches_the_queue`'s
  two halves), `Rubric:`, `Blind:`, `Held-out:`, `Scoreboard:`, `Mapgen:`,
  `Endpoint`, `Clock:`, `Hud:` and `Play:` lines, each as its Rust guard
  reads it: compared whole, or parsed where the guard parses (`Scoreboard:`,
  `Mapgen:`, `Endpoint`, `Play:`, and `Hud:` by its clauses' prefixes).

**And the readings' ledger's own test** (the pass of 2026-12-22, third).
Book 5525 struck a row of the ledger and reworded the count it then stated, and
its gate went red at the offline step (`2babc5ad8`, mended by hand). So where
the ledger moved since the last booking, committed or not, the tree's
`test_ledger.py` runs on the tree's ledger, and its red refuses: an open count
written back into the file is one (the pass of 2026-12-25).

**And the rows an item says it strikes** (the pass of 2026-12-25,
evening). Item 5654 said "one row struck" and its lane struck none. Where a
leaving item's paragraph says `<n> row(s) struck`, a number or a word to
twelve, the ledger's open count is that many below the count on the first
parent of its lane's merge, another lane's strikes since then set aside, or
the booking refuses with both counts; `--strikes-differ "<why>"` books it
and prints the reason. **And a row the item's journal says is `BUILT`** (the
pass of 2026-12-28: item 5693's paragraph named no row, its journal said one
was struck, and the ledger held it open): a paragraph of the journal that
names the ledger and says `BUILT` or `this strikes` is held to the ledger, by
the row's title where it quotes one and else by its family's open count
([`built_refusals`]). A row it names as another's it says `"<title>" stays
RATIFIED` of, and is asked nothing (item 5733's was refused, 2026-12-29). A
booking refuses, under the same flag; `--check` names them for every lane
merged since the last booking and refuses nothing.

**And the lanes at their gate** (the pass of 2026-12-29). Booking 5716 moved
`crates/sim/src/cities_tests.rs` under lane 5738's running gate, which that
lane had changed too, and the lane gated again, 48 minutes. For each worktree
`att-<N>` whose `release_gate.py --lane --item <N>` is running, a landing that
changes a file its branch changes refuses, with the files; a document alone
never does, nor a row list the gate itself lands on. `--under-a-gate "<why>"`
books it. **`book.py <item> --before-merge` asks the same of a branch not
merged yet**, exit 2 with the files, and books nothing: the merge is what
moves the base, so that is when to ask ([`under_a_gate`]).

**And a fold's list** (the pass of 2026-12-22, third). Folding a battery onto the headline
owes a pin in `diff/handlers.rs` that nothing asked for (gate-5539 red). A
battery that joined `SPENT` or `WHOLE_AS_FOUND` since the last booking
prints the four places a fold writes, and `--check` on the working tree runs
the test that reads the last two and refuses on its red (53 s after a merge
of the simulation, 113 s in a cold tree, and the host budget's wait). A
booking and `--rev` print the command alone.

**A booking says the context of the row that books** (`handover.booking_line`;
the pass of 2026-12-28, evening), and past `CLEAR_AT_K` that the clear is
owed before another lane is merged. No session id, no lore or no row: nothing.

**And the list a closed battery leaves** (the pass of 2026-12-24, second).
The thirty-ninth closed at item 5603 and stood on `release_gate.py`'s kept
list to item 5629's booking, its eight games in every tier-1 gate between.
A battery whose rows all read whole is on the closed list and off the kept
one, or `--check` refuses, **and so does the booking** (the pass of
2026-12-28: at the forty-fourth's close no lane held the move, the last two
leaves being two lanes', and the booking only printed it): the refusal names
both lines of `release_gate.py`, and a move made in the tree is refused too
until `--also tools/release_gate.py` puts it in the commit. `--rev` prints
the write alone. `TIER1_KEPT_CLOSED` names those kept by decision.

**And the battery's two guards** (the pass of 2026-12-23, second). The
drain's gate went red in three minutes on a queue `--check` had passed: the
thirty-ninth read 4 of 8 at `74ec296f0` and no item booked the fortieth. So
it also holds `held_out.rs`'
`a_battery_past_its_trigger_has_its_successor_in_the_queue` and
`a_free_seat_takes_the_successor`: the rows whole and the open rows counted
from each battery's own scores, `SUCCESSOR_AT`, `PARITY_SEATS`, `ORDINALS`
and the item's words read from the guards. A booking that takes the newest
battery to its trigger mints the next in the same act (`--with`).

**And the packets' census** (the pass of 2026-12-24). A booking filed
run2939 and run2940 in `docs/RUNS.md` and named neither packet in a table
(`2e8f027b7`, mended by `7a811a041`), and the gate went red ten minutes in.
So it also holds `packets.rs`' `every_packet_is_wired_to_its_game_or_named`
by its own reading: the tables name each run once and count to `CENSUS`,
and the packets under `RON_GOLDEN_DIR` (`~/ron-golden`) of the runs this
tree files are exactly the tables'. It reads the disk, as the guard does;
a machine without the archive is told so on every run. The guard's other
two halves, a held packet's frame inside its word's length and the frame
each instrument values file names, stay the gate's.

Every bound and pin is read from the Rust that defines it, by `Tree.const`,
never copied here, and every guard's word from the guard's own source; one
that cannot be read refuses the booking rather than falling back to a
number, so a tree from before a guard existed (the merge pins' before
`ff9817cc6`) is refused as unreadable. `--check` holds the queue as it
stands to the same without booking (`--rev <commit>` reads the queue and
the tree at a commit: `python3 tools/book.py --check --rev ec15b46e0^`
replays the first slip, `--rev 62368cc8f^` the merge pins, `--rev
e893e8bb2^` the census). What it does not hold: `QUEUE_SECTIONS`' line
pins, the handoff's length, a section or a scoreboard line the queue lacks
(each guard fails on a missing line; this skips it), the lines rendered
from what source alone does not give (the AI track's words, `Long
captures:` to `Third map:` and the default map, are paths into a hundred
modules and closings; `Golden:` is `GOLDEN_WORDS`' verdict; `Parity:`,
the `Parity held out` lines and `Value sweep:` are computed from the
batteries' scores by functions; `Orders parity:` and `Recording:` no guard
reads), the documents' `name@address` citations
(`every_cited_address_names_its_function`), the other guards that read
`docs/DECISIONS.md` or the specifications, and the capture ledger's keys,
which are this port's own (each checked to stand in the guard); the guards
still read those. A slip written somewhere other than the queue,
`docs/DECISIONS.md` or the fidelity table (a lane's brief, a journal:
`View::boxed_item` stood in no committed queue) is not its to see.

**And the blind list** (the pass of 2026-12-25, evening). Item 5669, minted
through `--with`, cited `MainMenuBase::on_key_click`, a function no trace
enters, and gate-5661 went red on it eleven minutes in (`016f67a8b`). So it
also holds `blind.rs`' `the_blind_list_is_the_pinned_residue` over every
document of the tree with the booked queue in its place: `TRACES`, `NEVER`
and `HOOKS` read from the source, the citations and the traces read by
`cited` and `entered` ported (about six seconds for the traces' 5.8 GB). It
is a copy of the test's rule; `test_book.TheBlindList` holds it to the
Rust's own case for the grammar and to the red and its mend. Without the
export or a trace it says so and refuses nothing, as the test skips.

**And the live areas' sentence, and an item's own section** (the pass of
2026-12-27). `docs/CLIENT_INPUT.md` section 145.5's table is a lane's to move
and the sentence of `docs/TRACKS.md` and the handoff the booking's
(`the_areas_sentence_is_the_table_s`; a lane's guard forgives it): the refusal
prints the sentence owed. And item 5616 was minted on `RECGAME §238`, which
item 5593 had written, and no guard asks it: where an item a booking mints or
rewrites (`--check`, every item) names as its own a section another item holds,
the refusal names the next free stub ([`own_section_refusals`]). `--rev` asks
the first alone.

**A booking is its commit, and this makes it** (the pass of 2026-12-22,
second). The driver ran this into `| tail`; it refused, the pipe's exit was
0, and the `git commit` that came next claimed item 5521's booking over the
seats' words alone (`f24d3bfdd`; the booking is `571386e81`). So a queue git
tracks is written only with `--message` (repeated, a paragraph each, as
git's `-m`), and the write and the commit are one act: on a refusal, git's
own included, the file is as it was found and HEAD has not moved, whatever
reads the exit. The subject's `Book …` numbers, by `tranche.py`'s reading,
are exactly the items that leave; several leave in one commit, the
successors standing in the first one's place. The commit holds the queue as
it stands, the driver's hand edits of the handoff and the lanes line with
it, and each `--also <path>`; any other changed file is named and left out.
A queue git does not track (a copy) is written with no commit.

It does not mint a number, or know the seats' order: the guard
(`the_handoff_s_unseated_rows_stand_in_the_seats_order`) and
`queueledger.py` still read the file, and `tools/guard.sh the_handoff_s`
is the reflex after it.
"""
import itertools
import argparse
import ast
import atexit
import bisect
import operator
import os
import re
import shlex
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEAD = re.compile(r'(?m)^(\d{3,5})\. \*\*')


class Refused(Exception):
    pass


def spans(text):
    """`[(number, start, end)]` of the items, in the file's order. An item
    runs from its head to the blank line after it, that line included."""
    out = []
    for m in HEAD.finditer(text):
        blank = text.find('\n\n', m.start())
        out.append((int(m.group(1)), m.start(), len(text) if blank < 0 else blank + 2))
    return out


def numbers(text):
    return [n for n, _, _ in spans(text)]


def items(text):
    """`{number: paragraph}`."""
    return {n: text[a:b] for n, a, b in spans(text)}


def book(text, old, successors='', after=None, before=None, lines=()):
    """The queue's text with item `old` gone, `successors` standing in its
    place (or after or before the item named) and each of `lines`' words
    replaced. Raises `Refused`."""
    was = items(text)
    if len(was) != len(numbers(text)):
        raise Refused('the queue holds an item number twice')
    if old not in was:
        raise Refused(f'item {old} is not live in the queue')
    new = [n for n, _, _ in spans(successors)]
    if successors.strip() and (not new or not HEAD.match(successors.lstrip('\n'))):
        raise Refused('the successors do not open on an item (`NNNN. **`)')
    for n in new:
        if n in was:
            raise Refused(f'item {n} is already live in the queue')
    block = successors.strip('\n')
    block = block + '\n\n' if block else ''
    _, a, b = next(s for s in spans(text) if s[0] == old)
    if after is None and before is None:
        out = text[:a] + block + text[b:]
    else:
        out = text[:a] + text[b:]
        anchor = after if after is not None else before
        at = next((s for s in spans(out) if s[0] == anchor), None)
        if at is None:
            raise Refused(f'item {anchor} is not live in the queue to stand beside')
        i = at[2] if after is not None else at[1]
        out = out[:i] + block + out[i:]
    for old_words, new_words in lines:
        count = out.count(old_words)
        if count != 1:
            raise Refused(f'{old_words!r} stands {count} times in the queue; a line is named by words that stand once')
        out = out.replace(old_words, new_words)
    now = items(out)
    want = [n for n in was if n != old] + new
    if sorted(now) != sorted(want) or len(numbers(out)) != len(want):
        raise Refused(f'the queue would hold {sorted(now)} where the booking asks {sorted(want)}')
    moved = [n for n in was if n != old and now[n] != was[n]
             and not any(o in was[n] for o, _ in lines)]
    if moved:
        raise Refused(f'the booking would change item {moved[0]}, which it does not name')
    return out


# ---- the bounds and pins, read from the Rust that holds them ----

GUARD = 'crates/sim/src/docs_guard.rs'
CHECKSUM_RS = 'crates/rondata/src/checksum.rs'
PACKETS_RS = 'crates/rondata/src/diff/checksum_lines/packets.rs'
CORPUS_RS = 'crates/rondata/src/corpus.rs'
FRAMES_RS = 'crates/rondata/src/diff/checksum_frames.rs'
PACKET_GUARD = 'every_packet_is_wired_to_its_game_or_named'
FLOORS_RS = 'crates/rondata/src/diff/floors.rs'
FREE_TESTS_RS = 'crates/rondata/src/free/tests.rs'
AGES_RS = 'crates/rondata/src/free/ages.rs'
ARTDATA_RS = 'crates/rondata/src/artdata.rs'
START_RS = 'crates/rondata/src/diff/start.rs'
LOBBY_RS = 'crates/rondata/src/lobby.rs'
CENSUS_RS = 'crates/rondata/src/census.rs'
BLIND_RS = 'crates/rondata/src/blind.rs'
BATTERY_RS = 'crates/rondata/src/diff/battery.rs'
ENDPOINT_RS = 'crates/rondata/src/diff/endpoint.rs'
SCRIPT_RS = 'crates/rondata/src/script.rs'
CLOCK_RS = 'crates/render/src/clock.rs'
PLAY_RS = 'crates/client/src/play.rs'
GAME_END_RS = 'crates/rondata/src/diff/game_end.rs'
FIDELITY_RS = 'crates/client/src/play/fidelity.rs'
FIDELITY_MD = 'docs/CLIENT_FIDELITY.md'

INT_SUFFIX = r'(?:usize|isize|[iu](?:8|16|32|64|128))?'
TOKEN = re.compile(r'(?P<skip>\s+|//[^\n]*|/\*.*?\*/)|(?P<str>"(?:\\.|[^"\\])*")'
                   r'|(?P<int>0x[0-9a-fA-F_]+' + INT_SUFFIX + r'|\d[\d_]*' + INT_SUFFIX + r')'
                   r'|(?P<name>[A-Za-z_]\w*(?:::[A-Za-z_]\w*)*)|(?P<punct>[()\[\]{},:+\-*.&;])', re.S)
ESCAPE = re.compile(r'\\(u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|\n\s*|.)', re.S)
SIMPLE = {'n': '\n', 't': '\t', 'r': '\r', '0': '\0', '\\': '\\', '"': '"', "'": "'"}


def unescape(body):
    def one(m):
        e = m.group(1)
        if e.startswith('u{'):
            return chr(int(e[2:-1], 16))
        if e.startswith('x'):
            return chr(int(e[1:], 16))
        if e.startswith('\n'):
            return ''
        if e not in SIMPLE:
            raise ValueError(f'an escape `\\{e}` it does not read')
        return SIMPLE[e]
    return ESCAPE.sub(one, body)


class Unread:
    """A struct field `Expr` could not read: an error only when a rendering
    reads it, so a row's `setup: SOME_PATH` does not refuse its `off`."""

    def __init__(self, why):
        self.why = why


class Struct(dict):
    """A struct literal's fields, `{name: value or Unread}`."""

    def __init__(self, kind, fields):
        super().__init__(fields)
        self.kind = kind

    def __getitem__(self, name):
        if name not in self:
            raise Refused(f'`{self.kind}` has no field `{name}`')
        v = dict.__getitem__(self, name)
        if isinstance(v, Unread):
            raise Refused(f'`{self.kind}.{name}` cannot be read: {v.why}')
        return v


class Expr:
    """A Rust constant expression of literals (decimal and hex), tuples,
    arrays (`[v; n]` too), struct literals, `&`, `+ - *`, `.N`, `.len()`, `.field`,
    `Some`/`None` and the names of the same file's constants. Anything else
    raises `ValueError`: a pin it cannot read is refused, never guessed. A
    struct field it cannot read is `Unread`, refused when it is read."""

    def __init__(self, toks, lookup):
        self.t, self.i, self.lookup = toks, 0, lookup

    def peek(self):
        return self.t[self.i][1] if self.i < len(self.t) else None

    def next(self):
        if self.i >= len(self.t):
            raise ValueError('the expression ends early')
        self.i += 1
        return self.t[self.i - 1]

    def take(self, want):
        _, got = self.next()
        if got != want:
            raise ValueError(f'`{want}` expected, `{got}` read')

    def parse(self):
        v = self.sum()
        if self.i != len(self.t):
            raise ValueError(f'`{self.peek()}` after the expression')
        return v

    def sum(self):
        v = self.product()
        while self.peek() in ('+', '-'):
            op = self.next()[1]
            w = self.product()
            if type(v) is not int or type(w) is not int:
                raise ValueError(f'`{op}` on a non-integer')
            v = v + w if op == '+' else v - w
        return v

    def product(self):
        v = self.postfix()
        while self.peek() == '*':
            self.next()
            w = self.postfix()
            if type(v) is not int or type(w) is not int:
                raise ValueError('`*` on a non-integer')
            v = v * w
        return v

    def postfix(self):
        v = self.primary()
        while self.peek() == '.':
            self.next()
            kind, t = self.next()
            if kind == 'int' and type(v) is tuple:
                v = v[int(t)]
            elif t == 'len':
                self.take('(')
                self.take(')')
                v = len(v)
            elif kind == 'name' and isinstance(v, Struct):
                v = v[t]
            else:
                raise ValueError(f'`.{t}` it does not read')
        return v

    def primary(self):
        kind, t = self.next()
        if kind == 'int':
            if t.startswith('0x'):
                return int(re.match(r'0x[0-9a-fA-F_]+', t).group()[2:].replace('_', ''), 16)
            return int(re.match(r'[\d_]+', t).group().replace('_', ''))
        if kind == 'str':
            return unescape(t[1:-1])
        if t == '-':
            v = self.postfix()
            if type(v) is not int:
                raise ValueError('`-` on a non-integer')
            return -v
        if t == '&':
            return self.postfix()
        if t == '(':
            items, trailing = self.seq(')')
            return items[0] if len(items) == 1 and not trailing else tuple(items)
        if t == '[':
            return self.seq(']')[0]
        if kind == 'name' and self.peek() == '{':
            return self.struct(t)
        if kind == 'name':
            if t == 'None':
                return None
            if t in ('true', 'false'):
                return t == 'true'
            if t == 'Some':
                self.take('(')
                v = self.sum()
                self.take(')')
                return v
            if '::' in t:
                raise ValueError(f'`{t}` is a path, and it follows none')
            return self.lookup(t)
        raise ValueError(f'`{t}` it does not read')

    def struct(self, kind):
        """`Kind { field: expr, … }`: each field's tokens read on their own,
        so one it cannot read is `Unread` and the rest stand."""
        self.take('{')
        fields = {}
        while self.peek() != '}':
            k, name = self.next()
            if k != 'name' or '::' in name or self.peek() != ':':
                raise ValueError(f'`{kind} {{ {name}` is not a field it reads')
            self.take(':')
            start, depth = self.i, 0
            while self.i < len(self.t) and not (depth == 0 and self.peek() in (',', '}')):
                depth += {'(': 1, '[': 1, '{': 1, ')': -1, ']': -1, '}': -1}.get(self.peek(), 0)
                self.i += 1
            try:
                fields[name] = Expr(self.t[start:self.i], self.lookup).parse()
            except (ValueError, IndexError, TypeError, Refused) as e:
                fields[name] = Unread(str(e))
            if self.peek() == ',':
                self.next()
        self.take('}')
        return Struct(kind, fields)

    def seq(self, close):
        items, trailing = [], False
        while self.peek() != close:
            items.append(self.sum())
            trailing = False
            if close == ']' and len(items) == 1 and self.peek() == ';':
                self.next()
                n = self.sum()
                if type(n) is not int:
                    raise ValueError('an array repeated by a non-integer')
                items *= n
                break
            if self.peek() == ',':
                self.next()
                trailing = True
            elif self.peek() != close:
                raise ValueError(f'`,` or `{close}` expected, `{self.peek()}` read')
        self.take(close)
        return items, trailing


# **What a process has read once is not read again** (item 5783): a file at a commit named
# by its hash, by root and revision; a text and the addresses it cites, by git's name for
# the object; and a constant's tokens, a function's body and a
# tuple of the gate's, by the text they stand in, so a text that moved is read anew. The
# offline step replays some twenty bookings of the past through here, 221 askings that
# read the same files, tokens and documents over: 137 tests, 168 s.
FIXED = re.compile(r'[0-9a-f]{7,40}(?:\^\d*|~\d+)*\Z')
AT_A_COMMIT, TEXT_OF, CITED_IN = {}, {}, {}
TOKENS, BODIES, TUPLES = {}, {}, {}


class Blobs:
    """One `git cat-file --batch` over a repository, kept open: a `git show` a file is
    23 ms, and a replay of a booking reads a hundred."""

    kept = None

    def __init__(self, root):
        self.root = str(root)
        self.git = subprocess.Popen(['git', 'cat-file', '--batch'], cwd=root, stdin=subprocess.PIPE,
                                    stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)

    def read(self, spec):
        self.git.stdin.write(spec.encode() + b'\n')
        self.git.stdin.flush()
        head = self.git.stdout.readline().split()
        if len(head) != 3 or head[1] != b'blob':
            raise ValueError(f'{spec}: {head}')
        said = self.git.stdout.read(int(head[2]) + 1)[:-1]
        if len(said) != int(head[2]):
            raise ValueError(f'{spec}: cut')
        return head[0].decode(), said

    @classmethod
    def close(cls):
        blobs, cls.kept = cls.kept, None
        if blobs is not None:
            blobs.git.kill()
            blobs.git.communicate()


atexit.register(Blobs.close)


def blob(root, spec):
    """`(object, bytes)` of `revision:path` or of an object's name, or None where the
    reader has none to give: `git show` says why."""
    try:
        if Blobs.kept is None or Blobs.kept.root != str(root):
            Blobs.close()
            Blobs.kept = Blobs(root)
        return Blobs.kept.read(spec)
    except (OSError, ValueError):
        Blobs.close()  # What it had left to say would be the next one's answer.
        return None


class Tree:
    """The Rust a booking is held to: the working tree under `root`, or the
    tree at git revision `rev`."""

    def __init__(self, root=ROOT, rev=None):
        self.root, self.rev = Path(root), rev
        self.fixed = (str(self.root), rev) if rev is not None and FIXED.match(rev) else None
        self.texts = {} if self.fixed is None else AT_A_COMMIT.setdefault(self.fixed, {})
        self.since = False  # `base`, once asked
        self.batteries = None  # `battery_scores`, once read
        self.cited = []  # every constant read, `NAME (file:line)`, the ones it names first
        self.notes = []  # what a check could not read and so did not hold, said on every run
        self.unheld = []  # the checks a note says were skipped, in the summary's words

    def where(self):
        return '' if self.rev is None else f' at {self.rev}'

    def read(self, rel):
        if rel not in self.texts:
            if self.rev is None:
                try:
                    self.texts[rel] = (self.root / rel).read_text()
                except OSError as e:
                    raise Refused(f'cannot read {rel}: {e}')
            else:
                said = blob(self.root, f'{self.rev}:{rel}')
                if said is None:
                    got = subprocess.run(['git', 'show', f'{self.rev}:{rel}'], cwd=self.root,
                                         capture_output=True, text=True)
                    if got.returncode:
                        raise Refused(f'cannot read {rel}{self.where()}: {got.stderr.strip()}')
                    self.texts[rel] = got.stdout
                else:
                    # One text an object: most files stand unmoved from commit to commit.
                    name, raw = said
                    if name not in TEXT_OF:
                        TEXT_OF[name] = raw.decode().replace('\r\n', '\n').replace('\r', '\n')
                    self.texts[rel] = TEXT_OF[name]
        return self.texts[rel]

    def base(self):
        """The commit this booking is read against: the newest `Book …` on
        the first parents before it (a merge since then is this booking's
        landing), or the commit before it where there is none; None where
        `root` is no repository, so nothing says what moved."""
        if self.since is False:
            tip = 'HEAD' if self.rev is None else f'{self.rev}^'
            got = git(self.root, 'log', '--first-parent', '-400', '--format=%H %s', tip)
            rows = [line.split(' ', 1) for line in got.stdout.splitlines()] if got.returncode == 0 else []
            self.since = next((sha for sha, subject in rows if subject.startswith('Book ')),
                              rows[0][0] if rows else None)
        return self.since

    def moved(self, rel):
        """Whether `rel` changed since `base`, in a commit or in the tree."""
        if self.base() is None:
            return False
        got = git(self.root, 'diff', '--quiet', self.base(), *([self.rev] if self.rev else []), '--', rel)
        if got.returncode not in (0, 1):
            raise Refused(f'cannot diff {rel} against {self.base()[:9]}: {got.stderr.strip()}')
        return got.returncode == 1

    def const(self, rel, name, seen=()):
        """`(value, 'file:line')` of `const NAME` in `rel`, its expression
        evaluated. Refused when the file defines it other than once or its
        expression is not one `Expr` reads."""
        if name in seen:
            raise Refused(f'cannot read {name} from {rel}{self.where()}: it is defined by itself')
        text = self.read(rel)
        if (text, name) not in TOKENS:
            TOKENS[text, name] = const_tokens(text, name)
        defined, line, toks, unreadable = TOKENS[text, name]
        if defined != 1:
            raise Refused(f'cannot read {name} from {rel}{self.where()}: '
                          f'it is defined {defined} times, and a pin is read from one definition')
        at = f'{rel}:{line}'
        try:
            if unreadable:
                raise ValueError(unreadable)
            # Evaluated anew each time: a value is a list its caller may write.
            value = Expr(list(toks), lambda n: self.const(rel, n, seen + (name,))[0]).parse()
        except (ValueError, IndexError, TypeError) as e:
            raise Refused(f'cannot read {name} from {at}{self.where()}: {e}')
        self.cited.append(f'{name} ({at})')
        return value, at

    def bound(self, name):
        """`(n, 'file:line')` of an integer bound of `docs_guard.rs`."""
        v, at = self.const(GUARD, name)
        if type(v) is not int:
            raise Refused(f'cannot read {name} from {at}{self.where()}: it is not an integer')
        return v, at


def const_tokens(text, name):
    """`(times defined, line, tokens, what could not be read)` of `const name` in a text."""
    heads = list(re.finditer(r'\bconst\s+' + re.escape(name) + r'\s*:[^=]*=', text))
    if len(heads) != 1:
        return len(heads), None, (), None
    line = text.count(chr(10), 0, heads[0].start()) + 1
    toks, depth, pos = [], 0, heads[0].end()
    while True:
        m = TOKEN.match(text, pos)
        if not m:
            return 1, line, (), f'unreadable at {text[pos:pos + 24]!r}'
        pos = m.end()
        kind, tok = m.lastgroup, m.group()
        if kind == 'skip':
            continue
        if kind == 'punct' and tok in '([{':
            depth += 1
        elif kind == 'punct' and tok in ')]}':
            depth -= 1
        elif tok == ';' and depth == 0:
            return 1, line, tuple(toks), None
        toks.append((kind, tok))


def rust_lines(text):
    """`str::lines`: split on a newline, a trailing CR dropped, no last empty line."""
    out = text.split('\n')
    if out and out[-1] == '':
        out.pop()
    return [line[:-1] if line.endswith('\r') else line for line in out]


def opens_item(lines, i):
    """`docs_guard.rs`' reading: after a blank line (or first), a line whose
    words before its first `. ` parse as a `u32`."""
    n, sep, _ = lines[i].partition('. ')
    return ((i == 0 or not lines[i - 1].strip()) and bool(sep)
            and re.fullmatch(r'\+?\d+', n) is not None and int(n) < 2 ** 32)


def open_items(text):
    """`[(number, lines, line index)]`, as `docs_guard.rs`' `open_items`."""
    lines, out, i = rust_lines(text), [], 0
    while i < len(lines):
        if opens_item(lines, i):
            n = 0
            while i + n < len(lines) and lines[i + n].strip():
                n += 1
            out.append((int(lines[i].partition('. ')[0]), n, i))
            i += n
        else:
            i += 1
    return out


def item_lines(lines):
    """Which lines are an item's, its closing blank line included, as
    `docs_guard.rs`' `queue_item_lines`."""
    mark, i = [False] * len(lines), 0
    while i < len(lines):
        if opens_item(lines, i):
            while i < len(lines) and lines[i].strip():
                mark[i] = True
                i += 1
            if i < len(lines):
                mark[i] = True
                i += 1
        else:
            i += 1
    return mark


def section_bytes(text):
    """`[(heading, bytes, [(line number, bytes, line)])]` of every `## `
    section's bytes outside its items, as `docs_guard.rs`'
    `queue_byte_overruns` counts them: "Where things stand" by its first
    line alone."""
    lines = rust_lines(text)
    mark = item_lines(lines)
    have, first = [], False
    for i, line in enumerate(lines):
        if line.startswith('## '):
            have.append([line[3:], 0, []])
            first = True
            continue
        if not have:
            continue
        size = len(line.encode())
        if have[-1][0] == 'Where things stand':
            if first:
                have[-1][1] = size
                have[-1][2].append((i + 1, size, line))
        elif not mark[i]:
            have[-1][1] += size + 1
            have[-1][2].append((i + 1, size, line))
        first = False
    return [tuple(h) for h in have]


def item_refusals(text, tree):
    cap, cap_at = tree.bound('ITEM_LINES')
    most, most_at = tree.bound('OPEN_ITEMS')
    items = open_items(text)
    out = [f'item {n} is {size} lines (docs/QUEUE.md:{i + 1}); the cap is ITEM_LINES = {cap} '
           f'({cap_at}{tree.where()}). Shorten the item you are booking' for n, size, i in items if size > cap]
    if len(items) > most:
        out.append(f'the queue would book {len(items)} open items; the cap is OPEN_ITEMS = {most} '
                   f'({most_at}{tree.where()}). Finish one, or park one')
    return out


def byte_refusals(text, tree):
    ceilings, at = tree.const(GUARD, 'QUEUE_SECTION_BYTES')
    if not (type(ceilings) is list and all(type(c) is tuple and len(c) == 2 and type(c[0]) is str
                                           and type(c[1]) is int for c in ceilings)):
        raise Refused(f'cannot read QUEUE_SECTION_BYTES from {at}{tree.where()}: not a list of (heading, bytes)')
    have = section_bytes(text)
    out = []
    for heading, ceiling in ceilings:
        found = next((h for h in have if h[0] == heading), None)
        if found is None or found[1] <= ceiling:
            continue
        n, size, line = max(found[2], key=lambda r: r[1])
        out.append(f'docs/QUEUE.md\'s "{heading}" would hold {found[1]:,} bytes outside its items against '
                   f'QUEUE_SECTION_BYTES\' ceiling of {ceiling:,} ({at}{tree.where()}); its longest line, '
                   f'docs/QUEUE.md:{n} `{line[:48]}…`, is {size:,} bytes. A standing rule is docs/LOOP.md\'s '
                   'and a booking\'s story its journal\'s: cut what is not state, and never raise the ceiling')
    return out


def sections_whole(text):
    """`[(heading, bytes)]` of every `## ` section, the preamble first under
    '', as `docs_guard.rs`' `sections`: from its heading's line to the next,
    newlines in, less what a `~~` pair within the section strikes."""
    raw, out, starts, pos = text.encode(), [['', 0]], [], 0
    for line in rust_lines(text):
        size = len(line.encode()) + 1
        if line.startswith('## '):
            out.append([line[3:], 0])
            starts.append(pos)
        out[-1][1] += size
        pos += size
    opened = None
    for m in re.finditer(rb'~~', raw):
        i = m.start()
        if raw[max(i - 1, 0):i] == b'~' or raw[i + 2:i + 3] == b'~':
            continue  # a `~~~` fence
        section = bisect.bisect_right(starts, i)
        if opened is not None and bisect.bisect_right(starts, opened) == section:
            out[section][1] -= max(i - opened, 0)
            opened = None
        else:
            opened = i + 2
    return [tuple(s) for s in out]


SECTION_GUARD = 'a_section_over_the_ceiling_may_not_grow'
# The guard's rule, as its body and `sections`' spell it: this reading is a copy.
SECTION_RULE = ((SECTION_GUARD, ('let bound = pin.unwrap_or(SECTION_CEILING);', 'if size > bound {',
                                 'if size <= SECTION_CEILING {')),
                ('sections', ('line.strip_prefix("## ")', '+= line.len() + 1', 'text.match_indices("~~")')))


def section_refusals(text, tree):
    """`docs_guard.rs`' `SECTION_GUARD` over the queue: every `## ` section
    whole, its items in, at `SECTION_CEILING` or its row of `OVER`."""
    for name, shapes in SECTION_RULE:
        body, at = rust_fn(tree, GUARD, name)
        gone = [s for s in shapes if s not in body]
        if gone:
            raise Refused(f'cannot read {name} from {at}{tree.where()}: `{gone[0]}` is not there; the guard changed, '
                          'and this reading with it')
        if name == SECTION_GUARD:
            guard_at = at
    ceiling, ceiling_at = tree.bound('SECTION_CEILING')
    over, over_at = tree.const(GUARD, 'OVER')
    pins = {heading: pin for name, heading, pin in over if name == 'QUEUE.md'}
    out = []
    for heading, size in sections_whole(text):
        bound = pins.get(heading, ceiling)
        label = f'"{heading}"' if heading else 'preamble'
        if size > bound:
            named = (f'its row of OVER, {bound:,} ({over_at}{tree.where()})' if heading in pins
                     else f'SECTION_CEILING = {bound:,} ({ceiling_at}{tree.where()})')
            out.append(f"docs/QUEUE.md's {label} would hold {size:,} bytes whole, its items in, against {named}: "
                       f'{size - bound:,} to cut. {SECTION_GUARD} ({guard_at}) reds the gate on it. Shorten an item '
                       'of this booking, or the lanes line')
        elif heading in pins and size <= ceiling:
            out.append(f"docs/QUEUE.md's {label} is {size:,} bytes, under SECTION_CEILING = {ceiling:,} "
                       f'({ceiling_at}{tree.where()}) with a row in OVER ({over_at}): delete the row')
    return out


class Pins:
    """Reads pins and keeps the names it read, for the refusal to cite."""

    def __init__(self, tree):
        self.tree, self.named = tree, []

    def __call__(self, rel, name):
        before = len(self.tree.cited)
        v, _ = self.tree.const(rel, name)
        self.named.extend(self.tree.cited[before:])
        return v


def tenths_k(n):
    tenths = (n + 50) // 100
    return f'{tenths // 10}k' if tenths % 10 == 0 else f'{tenths // 10}.{tenths % 10}k'


def checksum_line(pin, said=None):
    """`rondata::diff::floors::checksum_line`."""
    lines, of_lines = pin(CHECKSUM_RS, 'CHECKSUM_REPRODUCED')
    run, frame, _ = pin(CHECKSUM_RS, 'CHECKSUM_PACKET')
    state, of_state, size, of_size = pin(CHECKSUM_RS, 'CHECKSUM_STATE')
    packets, agree, counted = pin(PACKETS_RS, 'PACKETS_SCORE')
    on_disk = pin(PACKETS_RS, 'PACKETS_ON_DISK')
    return (f'Checksum: instrument {lines} of {of_lines} lines ({run} f{frame}) \u00b7 state {state} of {of_state} '
            f'lines, {size:,} of {of_size:,} bytes \u00b7 packets {packets} of {on_disk} \u00b7 lines {agree:,} '
            f'of {counted:,}'), None


def structure_line(pin, said=None):
    """`rondata::diff::floors::structure_line` of `STRUCTURE`, and
    `STRUCTURE_LINE_BEFORE_SHAPE` while it is `Some`."""
    parts = [f'{key} {tenths_k(n)}' if key in ('test-tails', 'sweep-lines') else f'{key} {n}'
             for key, n in pin(FLOORS_RS, 'STRUCTURE')]
    return 'Structure: ' + ' \u00b7 '.join(parts), pin(FLOORS_RS, 'STRUCTURE_LINE_BEFORE_SHAPE')


def renderer_line(pin, said=None):
    """`rondata::diff::floors::renderer_line`."""
    k, m = pin(FREE_TESTS_RS, 'RENDER_K'), pin(FREE_TESTS_RS, 'RENDER_M')
    frames, of_frames = pin(FREE_TESTS_RS, 'FRAMES_IN_REGISTER')
    pieces, of_pieces = pin(ARTDATA_RS, 'PIECES_DECODING')
    resolved, objects, lobbies = pin(AGES_RS, 'AGES_RESOLVED')
    return (f'Renderer: K {k} of M {m} \u00b7 frames {frames} of {of_frames} \u00b7 pieces {pieces} of {of_pieces} '
            f'\u00b7 resolved {resolved:,} of {objects:,} objects over {lobbies} lobbies'), None


def start_line(pin, said=None):
    """`rondata::diff::floors::start_line`."""
    where, word, length = pin(START_RS, 'START_WALKED')
    return (f'Start: {pin(START_RS, "START_BUILT")} of {pin(START_RS, "START_LOBBIES")} lobbies \u00b7 '
            f'{where} walked w{word} of {length // 1000},{length % 1000:03}'), None


def lobby_line(pin, said=None):
    """`rondata::diff::floors::lobby_line`."""
    lobbies = pin(START_RS, 'START_LOBBIES')
    return (f'Lobby: the page sets {pin(LOBBY_RS, "LOBBY_PAGE")} of {lobbies} lobbies \u00b7 starts '
            f'{pin(LOBBY_RS, "LOBBY_STARTS")} of {lobbies}, walked {pin(LOBBY_RS, "LOBBY_WALK")} frames \u00b7 '
            f'from the install alone {pin(LOBBY_RS, "LOBBY_FROM_INSTALL")} of {lobbies} \u00b7 a whole game on '
            f'{pin(LOBBY_RS, "LOBBY_WHOLE_GAMES")} of {len(pin(LOBBY_RS, "WHOLE_GAME_STYLES"))} maps'), None


# ---- the lines pass 1230 added: the census's and the client's first ----

DOT = ' \u00b7 '


def rust_int(s, signed=True):
    """Rust's `str::parse` of an `i64` (`signed`) or a `usize`: a sign, then
    digits only; None where it would be an `Err`."""
    if not re.fullmatch(r'[+-]?\d+' if signed else r'\+?\d+', s):
        return None
    n = int(s)
    return n if (-2 ** 63 <= n < 2 ** 63 if signed else n < 2 ** 64) else None


def trim_start_matches(s, prefix):
    while prefix and s.startswith(prefix):
        s = s[len(prefix):]
    return s


def census_line(pin, said=None):
    """`floors::the_handoff_s_census_is_the_pinned_share`: `census::
    SIMULATION_BACKED`, `SIMULATION_FUNCTIONS`, `SIMULATION_PORT_BACKED`."""
    backed, port = pin(CENSUS_RS, 'SIMULATION_BACKED'), pin(CENSUS_RS, 'SIMULATION_PORT_BACKED')
    return (f'Census: simulation backed {backed} of {pin(CENSUS_RS, "SIMULATION_FUNCTIONS")}{DOT}port {port}{DOT}'
            f'layout {backed - port}'), None


def fidelity_line(pin, said=None):
    """`client::play::fidelity::fidelity_inventory_matches_the_queue`'s
    queue half: `COUNTS` beside `STATES`, lowercased, on exactly one line."""
    counts, states = pin(FIDELITY_RS, 'COUNTS'), pin(FIDELITY_RS, 'STATES')
    return 'Client fidelity: ' + ', '.join(f'{n} {st.lower()}' for n, st in zip(counts, states)), None


def rubric_line(pin, said=None):
    """`floors::the_handoff_s_rubric_is_the_pinned_scorecard`."""
    c = {name: pin(CENSUS_RS, name) for name in (
        'RUBRIC_TERRITORY_PORTED', 'RUBRIC_TERRITORY_REPLACED', 'RUBRIC_TERRITORY_OPEN', 'SIMULATION_FUNCTIONS',
        'RUBRIC_LOCKSTEP_BYTES_TENTHS', 'RUBRIC_AGES_HELD', 'RUBRIC_UNIT_TYPES_SEEN', 'RUBRIC_UNIT_TYPES',
        'RUBRIC_UNIT_TYPES_EXCLUDED')}
    t = c['RUBRIC_LOCKSTEP_BYTES_TENTHS']
    return (f'Rubric: ported {c["RUBRIC_TERRITORY_PORTED"]}{DOT}replaced by design {c["RUBRIC_TERRITORY_REPLACED"]}'
            f'{DOT}open {c["RUBRIC_TERRITORY_OPEN"]} of {c["SIMULATION_FUNCTIONS"]}{DOT}lockstep bytes '
            f'{t // 10}.{t % 10} %{DOT}ages held {c["RUBRIC_AGES_HELD"]} of 8{DOT}unit types seen '
            f'{c["RUBRIC_UNIT_TYPES_SEEN"]} of {c["RUBRIC_UNIT_TYPES"] - c["RUBRIC_UNIT_TYPES_EXCLUDED"]}'), None


def blind_line(pin, said=None):
    """`floors::the_handoff_s_blind_list_is_the_pinned_count`: `blind::NEVER`
    net of `blind::RESIDUE`."""
    never, residue = len(pin(BLIND_RS, 'NEVER')), len(pin(BLIND_RS, 'RESIDUE'))
    return f'Blind: never {never}{DOT}residue {residue}{DOT}open {never - residue}', None


def held_out_line(pin, said=None):
    """`floors::the_handoff_s_held_out_line_is_the_pinned_battery`: a lobby
    of `battery::BATTERY` is whole when its count reaches its length."""
    battery = pin(BATTERY_RS, 'BATTERY')
    whole = [lobby['length'] for lobby in battery if lobby['count'] >= lobby['length']]
    return f'Held-out: {len(whole)} of {len(battery)} whole{DOT}shortest {min(whole, default=0)}', None


def scoreboard_line(pin, said=None):
    """`floors::the_handoff_s_scoreboard_is_the_floors`: one part per row of
    `FLOORS`, read as that test reads it (its `Long captures:` half is the
    AI lines', which this does not hold)."""
    rows = [(f['map'], f['ticks'], f['orders'], f['word']) for f in pin(FLOORS_RS, 'FLOORS')]

    def read(line):
        out = []
        for part in trim_start_matches(line, 'Scoreboard:').split('\u00b7'):
            t = part.split()
            if len(t) < 3 or '/' not in t[1] or not t[2].startswith('w'):
                return None
            ticks, orders = t[1].split('/', 1)
            nums = [rust_int(ticks), rust_int(orders), rust_int(t[2][1:])]
            if None in nums:
                return None
            out.append((t[0], *nums))
        return out
    return 'Scoreboard: ' + DOT.join(f'{m} {t}/{o} w{w}' for m, t, o, w in rows), lambda line: read(line) == rows


def mapgen_line(pin, said=None):
    """`floors::the_handoff_s_mapgen_is_the_pins`, by `mapgen_verdict`: the
    checksum, then one part per style of `MAPGEN`, commas allowed."""
    m = pin(FLOORS_RS, 'MAPGEN')
    rows = [('checksum', m['checksum'], m['checksum_of'])] + [(st['map'], st['ported'], st['phases'])
                                                            for st in m['styles']]

    def read(line):
        if not line.startswith('Mapgen:'):
            return None
        out = []
        for part in line[len('Mapgen:'):].split('\u00b7'):
            t = part.split()
            a, b = (rust_int(t[k].replace(',', '')) if len(t) > k else None for k in (1, 3))
            if a is None or b is None or t[2] != 'of':
                return None
            out.append((t[0], a, b))
        return out
    parts = [f'checksum {rows[0][1]} of {rows[0][2]}'] + [f'{n} {a} of {b} phases' for n, a, b in rows[1:]]
    return 'Mapgen: ' + DOT.join(parts), lambda line: read(line) == rows


def endpoint_line(pin, said=None):
    """`endpoint::the_handoff_s_endpoint_is_the_pinned_counts`: the frame,
    then each row of `ENDPOINTS`' `off` and `unlinked`, read as it reads
    them (the count before each keyword)."""
    frame = pin(ENDPOINT_RS, 'ENDPOINT_FRAME')
    rows = [(e['map'], e['off'], e['unlinked']) for e in pin(ENDPOINT_RS, 'ENDPOINTS')]

    def read(line):
        if ':' not in line:
            return None
        head, body = line.split(':', 1)
        if trim_start_matches(head, 'Endpoint ').strip().replace(',', '') != str(frame):
            return None
        out = []
        for part in body.split('\u00b7'):
            t = part.split()

            def before(kw):
                i = next((i for i, w in enumerate(t) if w.rstrip(',;') == kw), None)
                return rust_int(t[i - 1], signed=False) if i else None
            got = (before('off'), before('unlinked'))
            if not t or None in got:
                return None
            out.append((t[0], *got))
        return out
    return (f'Endpoint {frame}: ' + DOT.join(f'{m} {o} off, {u} unlinked' for m, o, u in rows),
            lambda line: read(line) == rows)


def tenths(thousandths):
    t = (thousandths + 50) // 100
    return f'{t // 10}' if t % 10 == 0 else f'{t // 10}.{t % 10}'


def clock_line(pin, said=None):
    """`floors::clock_line` of `render::clock::CLOCK`."""
    c = pin(CLOCK_RS, 'CLOCK')
    return (f'Clock: ceilings on {c["game"]}, {c["frames"]} frames off-screen from frame {c["from_frame"]}{DOT}'
            f'frame zero {tenths(c["frame_zero_ms"])} s{DOT}p99 {tenths(c["p99_frame_us"])} ms{DOT}slowest '
            f'{tenths(c["slowest_frame_us"])} ms (frame {c["slowest_at"]}, {c["slowest_cause"]}){DOT}peak '
            f'{c["peak_rss_mib"]} MiB'), None


def hud_clauses(pin):
    """`floors::hud_clauses`: `(its prefix, the clause)`."""
    b, bn = pin(SCRIPT_RS, 'HUD_BUTTONS')
    p, pn = pin(SCRIPT_RS, 'HUD_PANEL')
    r, rn = pin(SCRIPT_RS, 'HUD_BAR')
    c, cn = pin(SCRIPT_RS, 'HUD_CLOCK_PHOTOS')
    k, kn = pin(SCRIPT_RS, 'HUD_CLOCK_PACKETS')
    w, wn = pin(SCRIPT_RS, 'HUD_WOUNDED')
    return [
        ('buttons mint the clicked file', f'buttons mint the clicked file byte for byte, {b} of {bn} keyed orders'),
        ('the panel equals', f"the panel equals run1568's dump, {p:,} of {pn:,} values"),
        ('the bar equals', f'the bar equals the LEADERDATA record, {r:,} of {rn:,} values'),
        ('the clock reads',
         f"the clock reads the photographs' time, {c} of {cn}, and Game::tick on {k} of {kn} packets"),
        ("a wounded unit's panel equals", f"a wounded unit's panel equals run1571's dump, {w:,} of {wn:,} values"),
    ]


def hud_line(pin, said=None):
    """`floors::the_handoff_s_hud_line_is_the_pinned_counter`: each clause
    of `hud_clauses`, found by its prefix among the line's; the rest of the
    line is another item's. The mend moves the clauses that are wrong in
    place and appends the missing."""
    want = hud_clauses(pin)

    def found(line):
        have = line[len('Hud: '):].split(DOT)
        return have, [next((i for i, c in enumerate(have) if c.startswith(pre)), None) for pre, _ in want]
    if said is None:
        return 'Hud: ' + DOT.join(c for _, c in want), None
    have, at = found(said)
    for (_, clause), i in zip(want, at):
        if i is None:
            have.append(clause)
        else:
            have[i] = clause

    def accept(line):
        got, where = found(line)
        return all(i is not None and got[i] == clause for (_, clause), i in zip(want, where))
    return 'Hud: ' + DOT.join(have), accept


def play_line(pin, said=None):
    """`client::play::the_handoff_s_play_line_is_the_pin`, by `queue_line`:
    the line's first three words are `PLAY_ROWS`' `<held> of <rows>`."""
    held, rows = pin(PLAY_RS, 'PLAY_ROWS')

    def read(line):
        w = line[len('Play: '):].split()
        if len(w) < 3 or w[1] != 'of':
            return None
        return rust_int(w[0], signed=False), rust_int(w[2], signed=False)
    head = re.match(r'Play: \S+ of \S+', said or '')
    want = (f'Play: {held} of {rows}' + said[head.end():] if head
            else f'Play: {held} of {rows} rows held by a test')
    return want, lambda line: read(line) == (held, rows)


def game_end_line(pin, said=None):
    """`game_end::the_handoff_s_game_end_line_is_the_pin`: `GAME_END`."""
    whole, closed = pin(GAME_END_RS, 'GAME_END')
    return f"Game end: {whole} of {closed} closed games end on the original's tick", None


# The scoreboard lines a booking is held to: each one's prefix, the
# rendering its Rust guard compares it against, and how the guard finds it
# (`first`: the first line that starts with the prefix, its end trimmed;
# `once`: every such line, untrimmed, and there must be one). A rendering
# returns the line the pins say (the mend, given the line the queue says)
# and what else the guard accepts: None for nothing, a second line, or a
# reading of the line as the guard parses it. The renderings are pinned to
# the Rust's by `test_book.GatedQueue` on tips gated whole.
SCORE_LINES = (
    ('Checksum:', checksum_line, 'first'),
    ('Structure:', structure_line, 'first'),
    ('Renderer:', renderer_line, 'first'),
    ('Start:', start_line, 'first'),
    ('Lobby:', lobby_line, 'first'),
    ('Census:', census_line, 'first'),
    ('Client fidelity: ', fidelity_line, 'once'),
    ('Rubric:', rubric_line, 'first'),
    ('Blind:', blind_line, 'first'),
    ('Held-out:', held_out_line, 'first'),
    ('Scoreboard:', scoreboard_line, 'first'),
    ('Mapgen:', mapgen_line, 'first'),
    ('Endpoint ', endpoint_line, 'first'),
    ('Clock:', clock_line, 'first'),
    ('Hud: ', hud_line, 'first'),
    ('Play: ', play_line, 'first'),
    ('Game end:', game_end_line, 'first'),
)


def score_lines(text, prefix, how='first'):
    """`[(line number, line)]` of the lines that start `prefix` as the Rust
    guard finds them: the first, its end trimmed (`first`), or every one as
    it stands (`once`)."""
    found = [(i + 1, line) for i, line in enumerate(rust_lines(text)) if line.startswith(prefix)]
    return found if how == 'once' else [(n, line.rstrip()) for n, line in found[:1]]


def score_line(text, prefix):
    """`(line number, line)` of the first line that starts `prefix`, its
    end trimmed, as the Rust guards find it; or None."""
    found = score_lines(text, prefix)
    return found[0] if found else None


def checked_lines(text, tree):
    """The prefixes of `SCORE_LINES` the queue carries, each rendered."""
    out = []
    for prefix, render, how in SCORE_LINES:
        found = score_lines(text, prefix, how)
        if found:
            render(Pins(tree), found[0][1])
            out.append(prefix.strip())
    return out


def line_refusals(text, tree):
    out = []
    for prefix, render, how in SCORE_LINES:
        found = score_lines(text, prefix, how)
        if not found:
            continue
        name = prefix.rstrip(' ')
        if len(found) > 1:
            out.append(f'docs/QUEUE.md carries the `{name}` line {len(found)} times (lines '
                       f'{", ".join(str(n) for n, _ in found)}), and its guard reads one: delete all but one')
            continue
        n, said = found[0]
        pin = Pins(tree)
        want, accept = render(pin, said)
        if said == want or (callable(accept) and accept(said)) or (type(accept) is str and said == accept):
            continue
        sep = ', ' if how == 'once' else DOT
        a, b = said.split(sep), want.split(sep)
        if len(a) == len(b):
            diff = '; '.join(f'it says `{x}` where the pins say `{y}`' for x, y in zip(a, b) if x != y)
        else:
            diff = f'it says `{said}` where the pins say `{want}`'
        out.append(f'docs/QUEUE.md:{n}, the `{name}` line, is not the tree\'s pins{tree.where()}: {diff} '
                   f'(read from {", ".join(pin.named)}). Move it: --line {shlex.quote(said)} {shlex.quote(want)}')
    return out


def fidelity_refusals(text, tree):
    """`fidelity_inventory_matches_the_queue`'s other half, read where the
    queue carries the line: `docs/CLIENT_FIDELITY.md`'s rows, counted by
    `inventory` ported, are `COUNTS`."""
    if not score_lines(text, 'Client fidelity: ', 'once'):
        return []
    states, (counts, at) = tree.const(FIDELITY_RS, 'STATES')[0], tree.const(FIDELITY_RS, 'COUNTS')
    have, doc = [0] * len(states), f'{FIDELITY_MD}{tree.where()}'
    rows = [line for line in rust_lines(tree.read(FIDELITY_MD)) if line.startswith('| F')]
    for k, line in enumerate(rows, 1):
        cols = [c.strip() for c in line.split('|')]
        if len(cols) != 6 or cols[1] != f'F{k:02}' or not cols[2] or not cols[4] or cols[3] not in states:
            return [f'{doc}: row {line!r} is not F{k:02} with a state of {"/".join(states)} and its evidence '
                    f'(fidelity_inventory_matches_the_queue, {FIDELITY_RS})']
        have[states.index(cols[3])] += 1
    if have != list(counts):
        return [f'{doc} counts {have} by state where COUNTS ({at}{tree.where()}) is {list(counts)}: re-pin COUNTS '
                'on the merged tree, and the `Client fidelity:` line with it']
    return []


# ---- the runs the queue names (pass 1230) ----

LEDGER_PY = 'tools/queueledger.py'
RUNS_MD = 'docs/RUNS.md'


def run_refusals(text, tree):
    """`queueledger.py`'s rule that a run the queue names is filed: its own
    `named_runs` and `unfiled_runs`, compiled from the tree's source, read
    the queue against the tree's `docs/RUNS.md`. A run said to come whose
    take stands on disk is that guard's note, never a failure, so the
    archive is not read."""
    try:
        mod = ast.parse(tree.read(LEDGER_PY))
    except SyntaxError as e:
        raise Refused(f'cannot read {LEDGER_PY}{tree.where()}: {e}')
    fns = {n.name: n for n in mod.body if isinstance(n, ast.FunctionDef) and n.name in ('named_runs', 'unfiled_runs')}
    if len(fns) != 2:
        raise Refused(f'cannot read named_runs and unfiled_runs from {LEDGER_PY}{tree.where()}: '
                      f'{len(fns)} of the two found; the guard changed, and this reading with it')
    at = f'{LEDGER_PY}:{fns["unfiled_runs"].lineno}'
    try:
        space = {'re': re}
        exec(compile(ast.Module(body=list(fns.values()), type_ignores=[]), LEDGER_PY, 'exec'), space)
        owed, _ = space['unfiled_runs'](text, tree.read(RUNS_MD), None)
    except Refused:
        raise
    except Exception as e:  # the tree's own code: whatever it raises, it cannot be read
        raise Refused(f'cannot run unfiled_runs ({at}{tree.where()}): {e!r}')
    tree.cited.append(f'unfiled_runs ({at})')
    out = []
    for n in owed:
        m = re.search(r'\brun ?%d(?!\d)' % n, text)
        line = text.count('\n', 0, m.start()) + 1 if m else '?'
        out.append(f'docs/QUEUE.md:{line} names run{n}, and {RUNS_MD}{tree.where()} files no `## run{n}` section: '
                   f'queueledger.py\'s unfiled_runs ({at}) reds the gate\'s pins step. Say it is to come where it '
                   f'is named (`run{n} reserved`, `the next run {n}`, `run{n} is <a live item>\'s`), or file it')
    return out


# ---- the guards' own readings (pass 1229) ----

GATE_PY = 'tools/release_gate.py'
GATE_TEST = 'tools/explore/test_release_gate.py'
ROWS_GUARD = 'test_every_open_row_in_the_queue_is_a_merge_pin'
# The test's rule as it stands, and as a tree before 2026-12-21 wrote it.
ROWS_RULES = ('gate.unpinned_rows(queue)', 'any(row in pin for pin in gate.MERGE_PINS)')
CLOSED_GUARD = 'test_every_row_s_merge_pin_is_an_open_row_in_the_queue'
DECISIONS_MD = 'docs/DECISIONS.md'
DECISIONS_GUARD = 'every_decision_has_an_index_row'
CAPTURE_GUARD = 'a_capture_booked_on_a_map_cites_the_window_the_disk_holds'
EXPORT_GUARD = 'a_function_a_booking_names_is_in_the_export'
STR = r'"((?:\\[\s\S]|[^"\\])*)"'
RUST_SKIP = re.compile(r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/|\'(?:\\u\{[0-9a-fA-F]+\}|\\.|[^\\\'])\'', re.S)


def rust_fn(tree, rel, name):
    """`(body, 'file:line')` of `fn name` in `rel`: its braces matched past
    strings, chars and comments. Refused unless the file defines it once."""
    text = tree.read(rel)
    if (text, name) not in BODIES:
        BODIES[text, name] = fn_body(text, name)
    defined, line, body = BODIES[text, name]
    if defined != 1:
        raise Refused(f'cannot read fn {name} from {rel}{tree.where()}: it is defined {defined} times')
    at = f'{rel}:{line}'
    if body is None:
        raise Refused(f'cannot read fn {name} from {at}{tree.where()}: its braces do not close')
    tree.cited.append(f'{name} ({at})')
    return body, at


def fn_body(text, name):
    """`(times defined, line, body)` of `fn name` in a text; no body where its braces do not close."""
    heads = list(re.finditer(r'\bfn\s+' + re.escape(name) + r'\s*[(<]', text))
    if len(heads) != 1:
        return len(heads), None, None
    line = text.count(chr(10), 0, heads[0].start()) + 1
    start = text.find('{', heads[0].end())
    depth, pos = 0, start
    while 0 <= pos < len(text):
        m = RUST_SKIP.match(text, pos)
        if m:
            pos = m.end()
            continue
        depth += {'{': 1, '}': -1}.get(text[pos], 0)
        pos += 1
        if depth == 0:
            return 1, line, text[start:pos]
    return 1, line, None


def literal(body, pattern, what, at, tree, count=1):
    """The string literals `pattern` (with `STR` for each) captures in a
    guard's body, unescaped: exactly `count` of them, or at least one when
    `count` is None. Anything else refuses: the guard changed shape."""
    found = [tuple(unescape(g) for g in (m if type(m) is tuple else (m,)))
             for m in re.findall(pattern.replace('STR', STR), body)]
    if (len(found) != count) if count is not None else not found:
        raise Refused(f'cannot read {what} from {at}{tree.where()}: {len(found)} found where the guard held '
                      f'{count if count is not None else "some"}; the guard changed, and this reading with it')
    found = [f[0] if len(f) == 1 else f for f in found]
    return found[0] if count == 1 else found


def u32(s):
    """Rust's `str::parse::<u32>`."""
    return int(s) if re.fullmatch(r'\+?\d+', s) and int(s) < 2 ** 32 else None


def item_texts(text):
    """`[(number, text, line index)]` of the open items, as `docs_guard.rs`'
    `open_item_texts`."""
    lines = rust_lines(text)
    return [(n, '\n'.join(lines[i:i + size]), i) for n, size, i in open_items(text)]


def merge_pin_refusals(text, tree):
    """`test_release_gate.py`'s `test_every_open_row_in_the_queue_is_a_merge_pin`:
    each name `release_gate.open_row_pins` reads from the queue is an entry of
    `MERGE_PINS`, by the pin's whole last segment as `unpinned_rows` asks it
    (row 10 is no part of row 1059's pin). The function and the tuple are the tree's own,
    compiled and evaluated from its source; the test's rule is checked to
    stand in its file."""
    src = tree.read(GATE_PY)
    test = tree.read(GATE_TEST)
    test_at = re.search(r'def ' + ROWS_GUARD + r'\(', test)
    if test_at is None or not any(rule in test for rule in ROWS_RULES):
        raise Refused(f'cannot read {ROWS_GUARD} from {GATE_TEST}{tree.where()}: the test or its rule '
                      f'`{ROWS_RULES[0]}` is not there; the guard changed, and this reading with it')
    test_at = f'{GATE_TEST}:{test.count(chr(10), 0, test_at.start()) + 1}'
    try:
        mod = ast.parse(src)
    except SyntaxError as e:
        raise Refused(f'cannot read {GATE_PY}{tree.where()}: {e}')
    pins = [n for n in mod.body if isinstance(n, ast.Assign)
            and any(isinstance(t, ast.Name) and t.id == 'MERGE_PINS' for t in n.targets)]
    reads = [n for n in mod.body if isinstance(n, ast.FunctionDef) and n.name == 'open_row_pins']
    if len(pins) != 1:
        raise Refused(f'cannot read MERGE_PINS from {GATE_PY}{tree.where()}: it is assigned {len(pins)} times')
    if len(reads) != 1:
        raise Refused(f'cannot read open_row_pins from {GATE_PY}{tree.where()}: it is defined {len(reads)} times')
    pins_at, reads_at = f'{GATE_PY}:{pins[0].lineno}', f'{GATE_PY}:{reads[0].lineno}'
    try:
        pins = ast.literal_eval(pins[0].value)
        space = {'re': re}
        exec(compile(ast.Module(body=reads, type_ignores=[]), GATE_PY, 'exec'), space)
        reading = space['open_row_pins']
        named = {pin.rsplit('::', 1)[-1] for pin in pins}
        missing = [row for row in reading(text) if row not in named]
        where = {}
        for n, item, i in item_texts(text):
            for row in reading(item):
                where.setdefault(row, (n, i + 1))
    except Exception as e:  # the tree's own code: whatever it raises, it cannot be read
        raise Refused(f'cannot read open_row_pins ({reads_at}{tree.where()}) or MERGE_PINS ({pins_at}): {e!r}')
    tree.cited += [f'MERGE_PINS ({pins_at})', f'open_row_pins ({reads_at})']
    out = []
    for row in missing:
        n, line = where.get(row, ('?', '?'))
        number = re.search(r'_row_(\d+)$', row)
        out.append(f"item {n}'s open row {number.group(1) if number else '?'} (docs/QUEUE.md:{line}) has no merge "
                   f'pin: its score test `{row}` stands in no entry of MERGE_PINS ({pins_at}{tree.where()}), and '
                   f'{ROWS_GUARD} ({test_at}) reds the gate on it. Add the pin to MERGE_PINS in the commit that '
                   'mints the row')
    # The other way, where the tree holds the guard (item 5489).
    if f'def {CLOSED_GUARD}(' in test:
        held = reading(text)
        out += [f'`{pin}` stands in MERGE_PINS ({pins_at}{tree.where()}) and no queue item holds its row open: '
                f'{CLOSED_GUARD} ({GATE_TEST}) reds the gate on it. Drop the pin in the commit that closes the row'
                for pin in pins if re.search(r'_score_as_pinned_row_\d+$', pin)
                and pin.rsplit('::', 1)[-1] not in held]
    return out


def decision_refusals(tree):
    """`docs_guard.rs`' `every_decision_has_an_index_row` on the tree's
    `docs/DECISIONS.md`: every `## N.` entry has its `- N <status> — …` row
    under `## Index`, every row an entry, every status one the guard reads.
    The index's heading, the row's separator and the statuses are the
    guard's literals, read from its body."""
    body, at = rust_fn(tree, GUARD, DECISIONS_GUARD)
    index = literal(body, r'in_index = h\.starts_with\(STR\)', 'the index heading', at, tree)
    sep = literal(body, r'rest\.split\(STR\)', "a row's separator", at, tree)
    exact = literal(body, r'status == STR', 'the statuses', at, tree, None)
    prefixes = literal(body, r'status\.starts_with\(STR\)', "the statuses' prefixes", at, tree, None)
    lines = rust_lines(tree.read(DECISIONS_MD))
    entries = [u32(h.partition('. ')[0]) for h in (line[3:] for line in lines if line.startswith('## '))
               if '. ' in h and u32(h.partition('. ')[0]) is not None]
    doc = f'{DECISIONS_MD}{tree.where()}'
    out, rows, in_index = [], [], False
    for line in lines:
        if line.startswith('## '):
            in_index = line[3:].startswith(index)
            continue
        if not in_index or not line.startswith('- '):
            continue
        n, _, rest = line[2:].partition(' ')
        if u32(n) is None:
            out.append(f'{doc}: index row {line!r} does not start with an entry number ({DECISIONS_GUARD}, {at})')
            continue
        status = rest.split(sep)[0]
        if not (status in exact or any(status.startswith(p) for p in prefixes)):
            out.append(f'{doc}: index row {u32(n)}: the status is {status!r}, not one of '
                       f'{" / ".join(exact + [p.strip() + " N" for p in prefixes])} ({DECISIONS_GUARD}, {at})')
        rows.append(u32(n))
    if not entries or not rows:
        out.append(f'{doc} has no `## N.` entries or no `## {index}` rows ({DECISIONS_GUARD}, {at})')
    out += [f'{doc}: entry {n} has no index row; write `- {n} standing{sep}<its title>` under `## {index}` '
            f'({DECISIONS_GUARD}, {at})' for n in entries if n not in rows]
    out += [f'{doc}: index row {n} names no entry ({DECISIONS_GUARD}, {at})' for n in rows if n not in entries]
    return out


def booked_frame(item):
    """`docs_guard.rs`' `booked_frame`: the number after the item's first
    `frame `, else its first of four digits or more, after its own number."""
    body = item.partition('. ')[2] if '. ' in item else item
    if 'frame ' in body:
        after = body.partition('frame ')[2]
        digits = ''.join(c for c in re.match(r'[0-9,]*', after).group() if c != ',')
        if digits and int(digits) < 2 ** 63:
            return int(digits)
    return next((int(d) for d in re.split(r'[^0-9]', body) if d and int(d) < 2 ** 63 and int(d) >= 1000), None)


LEDGER_KEYS = ('run:', 'mapstyle:', 'frame_window:', 'window:')


def capture_refusals(text, tree):
    """`docs_guard.rs`' `a_capture_booked_on_a_map_cites_the_window_the_disk_holds`:
    an open item that books a capture (`books_a_capture`: its word outside
    backticks, and not a chapter's) names a map, and cites every window of
    `tools/gamelog/captures.txt` on that map that spans its frame. The
    words, the maps and their styles in the guard's order, the ledger's path
    and the floor of windows it must parse are read from the guard's body;
    the ledger's keys are this port's, each checked to stand there."""
    body, at = rust_fn(tree, GUARD, CAPTURE_GUARD)
    pred, pred_at = rust_fn(tree, GUARD, 'books_a_capture')
    word = literal(pred, r'prose\.contains\(STR\)', "the predicate's word", pred_at, tree)
    unless = literal(pred, r'prose\.to_lowercase\(\)\.contains\(STR\)', "the predicate's exception", pred_at, tree)
    ledger_rel = literal(body, r'docs\(\)\.join\("\.\./((?:\\.|[^"\\])*)"\)', 'the ledger', at, tree)
    floor = re.findall(r'windows\.len\(\) >= (\d+)', body)
    maps = [(unescape(name), int(style)) for name, style in
            re.findall(r'text\.contains\(' + STR + r'\)\s*\{(?:\s*//[^\n]*)*\s*(\d+)\s*\}', body)]
    missing = [k for k in LEDGER_KEYS if f'strip_prefix("{k}")' not in body]
    if len(floor) != 1 or not maps or missing:
        raise Refused(f'cannot read {CAPTURE_GUARD} from {at}{tree.where()}: the floor, the maps or the ledger '
                      f'keys {missing} are not where they were; the guard changed, and this reading with it')
    floor = int(floor[0])
    windows, run, style, win = [], None, None, None
    for line in rust_lines(tree.read(ledger_rel)) + ['']:
        if not line.strip():
            if run is not None and style is not None and win is not None:
                windows.append((run, style) + win)
            run, style, win = None, None, None
        elif line.startswith('run:'):
            run = u32(line[4:].strip())
        elif line.startswith('mapstyle:'):
            style = u32(line[9:].strip())
        elif line.startswith('frame_window:') or line.startswith('window:'):
            v = line.partition(':')[2]
            ns = [int(x) for x in v.split() if re.fullmatch(r'[+-]?\d+', x) and -2 ** 63 <= int(x) < 2 ** 63]
            if len(ns) >= 2:
                win = (ns[0], ns[1])
    if len(windows) < floor:
        raise Refused(f'{ledger_rel}{tree.where()} parsed {len(windows)} windowed stanzas against the floor of '
                      f'{floor} ({at}); the ledger\'s form changed and the guard is checking nothing')
    out, cite = [], f'({CAPTURE_GUARD}, {at}{tree.where()})'
    for n, item, i in item_texts(text):
        prose = ''.join(item.split('`')[0::2])
        if word not in prose or unless in prose.lower():
            continue
        style = next((s for name, s in maps if name in item), None)
        if style is None:
            out.append(f'item {n} books a capture and names no map (docs/QUEUE.md:{i + 1}): the word `{word}` '
                       f'stands outside backticks {cite}. Name the map, or put the name that holds the word '
                       'in backticks')
            continue
        frame = booked_frame(item)
        if frame is None:
            continue
        out += [f'item {n} books a capture at {frame} and does not cite run{r} ({lo}..{hi}), which {ledger_rel} '
                f'says spans it {cite}' for r, s, lo, hi in windows
                if s == style and lo <= frame < hi and f'run{r}' not in item]
    return out


def strip_templates(name):
    """`docs_guard.rs`' `strip_templates`."""
    out, depth = [], 0
    for c in name:
        if c == '<':
            depth += 1
        elif c == '>':
            depth = max(depth - 1, 0)
        elif depth == 0:
            out.append(c)
    return ''.join(out)


def export_index_path(tree):
    """The export's index as the guard spells it, `{home}` its `HOME`."""
    body, at = rust_fn(tree, GUARD, EXPORT_GUARD)
    return Path(os.environ.get('HOME', '') + literal(body, r'format!\("\{home\}((?:\\.|[^"\\])*)"\)',
                                                     "the export's index", at, tree))


EXPORT = {}


def export_names(path):
    """The index's names, templates stripped, lowercased; read once a file."""
    stat = path.stat()
    key = (str(path), stat.st_mtime_ns, stat.st_size)
    if key not in EXPORT:
        EXPORT.clear()
        EXPORT[key] = {strip_templates(f[1]).lower() for f in
                       (line.split('\t') for line in rust_lines(path.read_text())) if len(f) > 1}
    return EXPORT[key]


def unknown_functions(text, known, ours):
    """`docs_guard.rs`' `unknown_functions`: every `Class::method` in `text`
    (a capitalised class, a lowercase method, not a path's tail) that
    `known` does not hold, `ours`' methods aside."""
    b, out, at = text.encode(), [], 0

    def ident(c):
        return chr(c).isascii() and (chr(c).isalnum() or c == ord('_'))
    while True:
        at = b.find(b'::', at)
        if at < 0:
            return out
        start, end = at, at + 2
        while start > 0 and ident(b[start - 1]):
            start -= 1
        while end < len(b) and ident(b[end]):
            end += 1
        cls, method = b[start:at].decode(), b[at + 2:end].decode()
        at += 2
        if (not cls or not method or not ('A' <= cls[0] <= 'Z') or not ('a' <= method[0] <= 'z')
                or (start > 0 and b[start - 1] == ord(':')) or cls == ours):
            continue
        name = f'{cls}::{method}'
        if name.lower() not in known and name not in out:
            out.append(name)


def export_refusals(text, tree):
    """`docs_guard.rs`' `a_function_a_booking_names_is_in_the_export`: a
    `Class::method` an open item names is a row of the export's index,
    `OUR_TYPE`'s aside. With no index on this machine it says so and
    refuses nothing, as the guard skips."""
    path = export_index_path(tree)
    ours, ours_at = tree.const(GUARD, 'OUR_TYPE')
    _, at = rust_fn(tree, GUARD, EXPORT_GUARD)
    if not path.is_file():
        tree.notes.append(f'no {path} (the Ghidra export is not on this machine): the names the items cite '
                          f'are not checked against it ({EXPORT_GUARD} skips too), and it refuses nothing')
        tree.unheld.append("the export's names")
        return []
    known = export_names(path)
    if any(n.startswith(f'{ours.lower()}::') for n in known):
        return [f'the export holds a class named `{ours}` (OUR_TYPE, {ours_at}{tree.where()}): the exemption '
                f'is no longer safe ({EXPORT_GUARD}, {at})']
    return [f'item {n} names `{name}`, which the export does not hold ({path}; {EXPORT_GUARD}, {at}'
            f'{tree.where()}; docs/QUEUE.md:{i + 1}). Name the export\'s row, or ours as ours (`open()`, '
            f'`{ours}::…`)' for n, item, i in item_texts(text) for name in unknown_functions(item, known, ours)]


# ---- the blind list (the pass of 2026-12-25, evening) ----

BLIND_TEST = 'the_blind_list_is_the_pinned_residue'
TRACE_LOGS = 'ron-data/AppData/Roaming/Microsoft Games/Rise of Nations/Logs'  # `testenv::dump_dir`
TRACE_MAGIC, IMAGE_BASE = 0x544E4F52, 0x00400000
TRACE_PIECE = 32 << 20  # bytes of a trace read at once: a multiple of a record's 32
TRACE_BUFFER = bytearray()
CITED_AT = re.compile(r'@(?:\n[ \t]*)?(00[0-9a-f]{6})')
NAME_END = re.compile(r'[A-Za-z0-9_:~<>]+\Z')


def cited(text):
    """`blind.rs`' `cited`: every address written `name@00xxxxxx`, a line
    break and its indentation allowed after the `@`."""
    out = []
    for m in CITED_AT.finditer(text):
        name = NAME_END.search(text, max(0, m.start() - 400), m.start())
        if name and re.search(r'[A-Za-z_]', name.group()):
            out.append(int(m.group(1), 16))
    return out


def documents(tree):
    """`(path under docs/, git's name for it, bytes)` of every `.md` of the tree, which has no
    name, or of its commit, whose bytes `blob` reads by the name."""
    if tree.rev is None:
        root = tree.root / 'docs'
        for p in sorted(root.rglob('*.md')):
            yield str(p.relative_to(root)), None, p.read_bytes()
        return
    got = subprocess.run(['git', 'ls-tree', '-r', '-z', tree.rev, 'docs/'], cwd=tree.root, capture_output=True)
    if got.returncode or not got.stdout:
        raise Refused(f'cannot read docs/{tree.where()}: {got.stderr.decode(errors="replace").strip() or "none there"}')
    for row in got.stdout.decode().split('\0')[:-1]:
        (_, kind, name), rel = row.split('\t')[0].split(), row.split('\t', 1)[1]
        if kind == 'blob' and rel.endswith('.md'):
            yield rel.removeprefix('docs/'), name, None


ENTERED = {}
SEEN = {}


def entered(path, hooks, keep=None):
    """`blind.rs`' `entered`: the functions a trace's `HIT` records name, at
    the export's numbering, and each hook whose kind of record it holds.
    None when the file is no trace. Read once a file. `keep`, a frozenset,
    is the addresses a caller will ask about: a log names up to a million
    distinct ones, and 188 such sets kept whole were 1.1 GiB."""
    stat = path.stat()
    key = (str(path), stat.st_mtime_ns, stat.st_size)
    if keep is not None or key not in ENTERED:
        # A piece at a time: one log is 1.9 GiB, and read whole it took this
        # tool's tests past the offline step's 1,024 MiB (the gate of 2026-12-27).
        vas, kinds = set(), set()
        with path.open('rb') as f:
            head = f.read(32)
            if len(head) < 32:
                return None
            first = memoryview(head).cast('I')
            if first[0] != TRACE_MAGIC:
                return None
            base = first[2]
            raw = None if keep is None else {(a - IMAGE_BASE + base) % 2 ** 32 for a in keep}
            # One buffer for every piece of every log: a fresh 32 MiB of bytes
            # a piece left the process at 900 MiB with 11 MiB of it Python's.
            if len(TRACE_BUFFER) != TRACE_PIECE:
                TRACE_BUFFER[:] = bytes(TRACE_PIECE)
            while True:
                got = f.readinto(TRACE_BUFFER)
                words = memoryview(TRACE_BUFFER)[:got - got % 32].cast('I')
                if not len(words):
                    break
                seen = words[0::8]
                kinds.update(seen)
                if raw is None:
                    vas.update(va for kind, va in zip(seen, words[1::8]) if kind == 0)
                else:  # asked of the set as it is read: the whole set of a log is never built
                    vas |= raw.intersection(itertools.compress(words[1::8], map(operator.not_, seen)))
                full = got == TRACE_PIECE
                del words, seen
                if not full:
                    break
        hits = {(va - base + IMAGE_BASE) % 2 ** 32 for va in vas}
        if keep is not None:
            # Not kept: a tree's `keep` is its own, so a replay over many trees
            # held 188 sets a tree (132 MiB each) and never asked one twice.
            return hits | {rva + IMAGE_BASE for rva, kind in hooks if kind in kinds}
        ENTERED[key] = (hits, kinds)
    hits, kinds = ENTERED[key]
    return hits | {rva + IMAGE_BASE for rva, kind in hooks if kind in kinds}


def citations(tree):
    """`(path under docs/, the addresses it cites)` of every `.md` the Rust reads."""
    out = []
    for rel, name, raw in documents(tree):
        if rel.startswith('audit/') and '-territory-' in rel:
            continue
        if name not in CITED_IN:
            if raw is None:
                _, raw = blob(tree.root, name) or (None, None)
                if raw is None:
                    raise Refused(f'cannot read docs/{rel}{tree.where()}: git has no object {name}')
            try:
                addresses = cited(raw.decode())
            except UnicodeDecodeError:
                addresses = []  # the Rust reads such a file as empty
            if name is None:
                out.append((rel, addresses))
                continue
            CITED_IN[name] = addresses
        out.append((rel, CITED_IN[name]))
    return out


def blind_refusals(text, tree):
    """`blind.rs`' `BLIND_TEST` over the tree's documents, `text` standing
    as the queue: a function cited, in the export and entered by no trace of
    `TRACES` is exactly a row of `NEVER`, in both directions."""
    index = export_index_path(tree)
    if not index.is_file():
        tree.unheld.append('the blind list')  # `export_refusals` says the export is not here
        return []
    _, at = rust_fn(tree, BLIND_RS, BLIND_TEST)
    walk, walk_at = rust_fn(tree, BLIND_RS, 'citations')
    left_out = 'rel.starts_with("audit/") && rel.contains("-territory-")'
    if left_out not in walk:
        raise Refused(f'cannot read citations from {walk_at}{tree.where()}: `{left_out}` is not there; the guard '
                      'changed, and this reading with it')
    (traces, _), (never, never_at), (hooks, _) = (tree.const(BLIND_RS, n) for n in ('TRACES', 'NEVER', 'HOOKS'))
    logs = Path(os.environ.get('RON_GAMELOG_DIR') or Path(os.environ.get('HOME', '')) / TRACE_LOGS)
    missing = [name for name in traces if not (logs / name).is_file()]
    if missing:
        tree.notes.append(f'no {missing[0]} in {logs} ({len(missing)} of {len(traces)} traces): the blind list is not '
                          f'checked ({BLIND_TEST} skips or panics on a cold log), and it refuses nothing')
        tree.unheld.append('the blind list')
        return []
    names = {int(f[0], 16): f[1] for f in (line.split('\t') for line in rust_lines(index.read_text())) if len(f) > 1
             and re.fullmatch(r'[0-9a-fA-F]{1,8}', f[0])}
    cites = {}
    for rel, addresses in [(r, a) for r, a in citations(tree) if r != 'QUEUE.md'] + [('QUEUE.md', cited(text))]:
        for a in addresses:
            if a in names:
                cites.setdefault(a, set()).add(rel)
    # The union is kept, a set a tree's list and never a set a log: the same
    # tree is asked many times in one booking, and each asking read 188 logs.
    keep = frozenset(names) | frozenset(never)
    stats = [(name, (logs / name).stat()) for name in traces]
    key = (tuple((name, st.st_mtime_ns, st.st_size) for name, st in stats), tuple(map(tuple, hooks)), hash(keep))
    if key not in SEEN:
        seen = set()
        for name in traces:
            got = entered(logs / name, hooks, keep)
            if got is None:
                raise Refused(f'{logs / name} is not a trace ({BLIND_TEST}, {at})')
            seen |= got
        SEEN[key] = seen
    seen = SEEN[key]
    blind, pinned = set(cites) - seen, set(never)
    out = [f'new on the blind list: `{names[a]}` at {a:08x} is cited ({", ".join(sorted(cites[a]))}) and no trace in '
           f'TRACES enters it: {BLIND_TEST} ({at}{tree.where()}) reds the gate on it. Add {a:#010x} to NEVER '
           f'({never_at}) in its order with a line that says why, and move the `Blind:` line; or name the function '
           'with no address' for a in sorted(blind - pinned)]
    out += [f'off the blind list: `{names.get(a, "?")}` at {a:08x} '
            f'{"is now entered" if a in seen else "is no longer cited"}: {BLIND_TEST} ({at}{tree.where()}) reds the '
            f'gate on it. Take it off NEVER ({never_at}), and move the `Blind:` line' for a in sorted(pinned - blind)]
    return out


# ---- the readings' ledger (the pass of 2026-12-22, third) ----

READINGS = ('docs/audit/2026-11-28-readings-1128.md', 'tools/ledger.py', 'tools/explore/test_ledger.py')


def ledger_refusals(tree):
    """`test_ledger.py` on the tree's own ledger, where the ledger moved
    since the last booking: its three files are written to a directory of
    their own, so a commit is tested as itself."""
    doc, _, test = READINGS
    if not tree.moved(doc):
        return []
    with tempfile.TemporaryDirectory() as d:
        for rel in READINGS:
            (Path(d) / rel).parent.mkdir(parents=True, exist_ok=True)
            (Path(d) / rel).write_text(tree.read(rel))
        got = subprocess.run([sys.executable, str(Path(d) / test)], capture_output=True, text=True)
    if got.returncode == 0:
        return []
    said = [line for line in got.stderr.splitlines() if line.strip()]
    names = [line for line in said if line.startswith(('FAIL: ', 'ERROR: '))]
    why = [line for line in said if re.match(r'[\w.]*(?:Error|Exception)\b', line)] or said[-1:]
    return [f'{doc}{tree.where()} moved since {tree.base()[:9]} and its own test is red ({test}, the gate\'s offline '
            f'step): {"; ".join(names)}: {"; ".join(why)}']


NUMBERS = ('one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve')
STRUCK = re.compile(r'\b(\d+|' + '|'.join(NUMBERS) + r')\s+(?:ledger\s+)?rows?\s+struck\b', re.I)


def says_struck(paragraph):
    """`(count, its words)` of the ledger's rows an item says it strikes, by
    its last such words (the count closes the paragraph); None without them."""
    found = list(STRUCK.finditer(paragraph))
    if not found:
        return None
    n = found[-1].group(1).lower()
    return int(n) if n.isdigit() else NUMBERS.index(n) + 1, ' '.join(found[-1].group().split())


def open_rows(tree):
    """`ledger.py --count` of a tree."""
    import ledger
    return sum(ledger.is_open(r) for r in ledger.rows(tree.read(READINGS[0])))


def strike_refusals(text, leaving, tree):
    """The rows the leaving items say they strike against the ledger: the
    open count on the first parent of their lanes' first merge, less the
    count on this tree, less what any other lane merged since struck. So a
    row the driver strikes after the merge counts, and another lane's never."""
    paragraphs = items(text)
    said = {n: says for n in leaving if (says := says_struck(paragraphs[n]))}
    if not said:
        return []
    log = git(tree.root, 'log', '--first-parent', '--merges', '-400', '--format=%H %s', tree.rev or 'HEAD')
    if log.returncode:
        tree.notes.append(f'{tree.root} is no repository: the rows struck are not counted')
        return []
    merges = [line.split(' ', 1) for line in log.stdout.splitlines()]  # newest first
    lane = {n: next((i for i, (_, subject) in enumerate(merges) if re.search(rf'\batt-{n}\b', subject)), None) for n in said}
    unmerged = [n for n, i in lane.items() if i is None]
    if unmerged:
        return [f'item {n} says `{said[n][1]}` and no merge of `att-{n}` stands on the first parents to count them on: '
                'say why with --strikes-differ "<why>"' for n in unmerged]
    first = max(lane.values())

    def at(rev):
        return open_rows(Tree(tree.root, rev))
    before, now = at(f'{merges[first][0]}^1'), open_rows(tree)
    others = sum(at(f'{sha}^1') - at(sha) for i, (sha, _) in enumerate(merges[:first]) if i not in lane.values())
    struck, want = before - now - others, sum(n for n, _ in said.values())
    if struck == want:
        return []
    who = ' and '.join(f'item {n} says `{words}`' for n, (_, words) in said.items())
    return [f'{who}, and the readings\' ledger has {before} open on the first parent of {merges[first][0][:9]} '
            f'({merges[first][1]}) and {now} open here' + (f', {others} of them struck by other lanes' if others else '')
            + f': struck {struck} where {want} {"was" if want == 1 else "were"} said. Strike the row in {READINGS[0]} '
            '(its status to `BUILT <sha> (<item>)`; --also carries the file), or say why with --strikes-differ "<why>"']


SAYS_BUILT = re.compile(r'\bBUILT\b|\bthis strikes\b')
SAYS_NONE = re.compile(r'\b(?:none|no)\b[^.;:]{0,40}\b(?:struck|built)\b', re.I)
# How a journal names a row it does not take (item 5733, 2026-12-29: refused over a paragraph that named
# another lane's two as BUILT and A-26's as staying). Close behind the name, so a row said BUILT ahead of
# one that stays is read still.
STAYS = r'''["`'*]*,?\s+(?:(?:which|that)\s+)?stays\s+RATIFIED\b'''


def disowned(words, rows):
    """`words` without each row, by its title or its family alone, that they
    say `stays RATIFIED`."""
    for title in sorted({r['title'] for r in rows}, key=len, reverse=True):
        if title in words:
            words = re.sub(r'(?:\bA-\d+\b[^\w.;]{1,6}(?:s\s["`]?)?)?' + re.escape(title) + STAYS, '', words)
    return re.sub(r'\bA-\d+\b' + STAYS, '', words)


def merged_lanes(tree, since=None):
    """`[(sha, item)]` of the lanes' merges on the first parents, newest first."""
    log = git(tree.root, 'log', '--first-parent', '--merges', '-400', '--format=%H %s',
              f'{since}..{tree.rev or "HEAD"}' if since else tree.rev or 'HEAD')
    found = ((line.split(' ', 1)[0], re.search(r'\batt-(\d+)\b', line)) for line in log.stdout.splitlines())
    return [(sha, int(m[1])) for sha, m in found if m]


def journal_of(tree, item):
    """`(path, text)` of the item's journal, or None."""
    if tree.rev is None:
        names = [f'docs/journal/{f.name}' for f in (tree.root / 'docs/journal').glob(f'*-item-{item}.md')]
    else:
        got = git(tree.root, 'ls-tree', '--name-only', tree.rev, 'docs/journal/')
        names = [f for f in got.stdout.splitlines() if f.endswith(f'-item-{item}.md')]
    return (max(names), tree.read(max(names))) if names else None


def built_refusals(leaving, tree):
    """The open rows of the readings' ledger that a leaving item's journal
    says are built. A paragraph (or a bullet) that names the ledger and says
    `BUILT` or `this strikes` is read, and not one that says none was. An
    open row whose title it quotes is named; where it quotes none, the
    families it names (`A-24`) whose open count is no lower than on the first
    parent of the lane's first merge, each with its open rows. Another lane's
    strike in the family hides one; nothing invents one. A row named to say
    it `stays RATIFIED` is not the item's ([`disowned`])."""
    import ledger
    out, merges = [], None
    for item in leaving:
        found = journal_of(tree, item)
        if found is None:
            continue
        path, text = found
        for paragraph in re.split(r'\n\s*\n|\n(?=\s*[-*] )', text):
            words = ' '.join(paragraph.split())
            if not ('ledger' in words.lower() and SAYS_BUILT.search(words)) or SAYS_NONE.search(words):
                continue
            rows = ledger.rows(tree.read(READINGS[0]))
            words = disowned(words, rows)
            if not SAYS_BUILT.search(words):
                continue
            now = [r for r in rows if ledger.is_open(r)]
            named = [r for r in now if r['title'] in words]
            if not named and not any(r['title'] in words for r in rows):
                merges = merged_lanes(tree) if merges is None else merges
                first = next((sha for sha, n in reversed(merges) if n == item), None)
                if first is None:
                    continue
                was = [r for r in ledger.rows(Tree(tree.root, f'{first}^1').read(READINGS[0])) if ledger.is_open(r)]
                for family in sorted(set(re.findall(r'\bA-\d+\b', words))):
                    held = [r for r in now if r['family'] == family]
                    if len(held) >= sum(r['family'] == family for r in was):
                        named += held
            if named:
                which = '; '.join(f'{r["family"]} / {r["title"]}' for r in named)
                out.append(f'{path}{tree.where()} says is built (`{words[:90]}`) what {READINGS[0]} holds open'
                           f'{", one of" if len(named) > 1 else ""}: {which}. Item {item} is booked with the row struck in '
                           f'the file (its status, from RATIFIED, to BUILT `<sha>` (item {item}; <document and section>); '
                           '--also carries the file). Where the journal names the row to say it is not the item\'s, it says so as '
                           '`"<its title>" stays RATIFIED`, the two words next to the title, and is asked nothing. Or say why '
                           'with --strikes-differ "<why>"')
    return out


# ---- a lane at its gate (the pass of 2026-12-29) ----

LANE_GATE = re.compile(r'^\S*[Pp]ython[\d.]*(?:\s+-\S+)*\s+\S*release_gate\.py\b(?=.*\s--lane\b).*?\s--item\s+(\d+)\b')


def process_table():
    import lanewait
    return lanewait.process_table()


def gated_lanes(tree, but=()):
    """`[(item, its worktree, pid, minutes, its --tests)]` of the lanes whose
    `release_gate.py --lane --item N` runs now, a worktree `att-N` of this
    repository each; `but` are the items being booked."""
    listed = git(tree.root, 'worktree', 'list', '--porcelain').stdout
    trees = {int(m[2]): Path(m[1]) for m in re.finditer(r'^worktree (.*/att-(\d+))$', listed, re.M)}
    out = {}
    for pid, (_, minutes, command) in sorted(process_table().items()) if set(trees) - set(but) else ():
        m = LANE_GATE.match(command)
        if m and int(m[1]) in trees and int(m[1]) not in but and int(m[1]) not in out:
            words = re.search(r'\s--tests((?:\s+(?!--)\S+)+)', command)
            out[int(m[1])] = (int(m[1]), trees[int(m[1])], pid, minutes, words[1].split() if words else [])
    return list(out.values())


def filters_read(cwd, rev, rel, tests):
    """Whether a live test of the Rust file `rel` at `rev` is one `tests` name."""
    import brief
    parts = Path(rel).parts
    if not (rel.endswith('.rs') and parts[0] == 'crates' and len(parts) > 3 and parts[2] in ('src', 'tests')):
        return False
    text = git(cwd, 'show', f'{rev}:{rel}').stdout
    names = brief.file_tests(text, brief.module_of(Path(rel), Path(*parts[:2])))
    return any(t in name for name, ignored in names.items() if not ignored for t in tests)


def under_a_gate(tree, landing, but):
    """`(refusals, notes)` of `landing`, `[(item, the commit before, its
    commit)]`, over the lanes at their gate now.

    A refusal is a lane whose gate will end `gate again`: a path its branch
    and the landing both change, less a document and what the gate itself
    lands on (`release_gate.row_list_overlap`, `split_paperwork`). A file the
    landing alone changes and the gate's `--tests` name a test of is a note:
    of the 44 merges under a gate before 2026-12-29 seven were of the first
    kind and ten more of the second, and each of the ten landed on its verdict."""
    import release_gate
    refused, notes = [], []
    for item, where, pid, minutes, tests in gated_lanes(tree, but):
        def run(argv, **kw):
            return subprocess.run(argv, **{**kw, 'cwd': where})
        age = f'{int(minutes)} min' if minutes is not None else 'age unread'
        for n, before, sha in landing:
            if git(where, 'merge-base', '--is-ancestor', sha, 'HEAD').returncode == 0:
                continue  # the lane's own tree holds it
            fork = git(where, 'merge-base', sha, 'HEAD').stdout.strip()
            moved = set(git(tree.root, 'diff', '--name-only', before, sha).stdout.split('\n')) - {''}
            moved = sorted(p for p in moved if not (p.startswith('docs/') and p.endswith('.md')))
            ours = set(git(where, 'diff', '--name-only', fork, 'HEAD').stdout.split('\n'))
            both = [p for p in moved if p in ours]
            both, _ = release_gate.split_paperwork(both, release_gate.row_list_overlap(sha, both, run=run))
            if both:
                refused.append(f"item {item}'s lane is at its gate (pid {pid}, {age}) and `att-{n}`'s landing changes "
                               f'{len(both)} file(s) that branch changes too: {", ".join(both)}. That gate then ends '
                               '`gate again`, a whole gate lost. Land it at the gate\'s exit (asked before the merge by '
                               f'`book.py {n} --before-merge`; a merge made and not pushed is undone till then), or say '
                               'why with --under-a-gate "<why>"')
            read = [p for p in moved if p not in ours and filters_read(tree.root, sha, p, tests)]
            if read:
                notes.append(f"item {item}'s gate reads {', '.join(read)} by its --tests, and `att-{n}`'s landing moves "
                             'it; that lane did not touch it and lands on its verdict, the booking gate the check')
    return refused, notes


def landing_of(tree, item):
    """`(item, where it forks, its tip)` of a lane's branch not merged yet."""
    for ref in (f'refs/heads/worktree-att-{item}', f'refs/remotes/origin/worktree-att-{item}'):
        tip = git(tree.root, 'rev-parse', '--verify', '--quiet', ref).stdout.strip()
        if tip:
            return item, git(tree.root, 'merge-base', 'HEAD', tip).stdout.strip(), tip
    raise Refused(f'no branch `worktree-att-{item}` here or on origin: nothing to ask the lanes at their gates about')


# ---- a fold's list (the same pass) ----

HELD_OUT_RS = 'crates/rondata/src/diff/held_out.rs'
HANDLERS_RS = 'crates/rondata/src/diff/handlers.rs'
HANDLERS_TEST = 'the_handlers_a_scored_game_enters_are_the_pinned_ones'
HANDLERS_COMMAND = ('zsh', 'tools/check.sh', 'test', '--release', '-p', 'rondata', '--', HANDLERS_TEST, '--nocapture')


def folded(tree):
    """The names on `held_out.rs`' `SPENT` and `WHOLE_AS_FOUND`, which its
    `folded()` chains: the batteries the headline counts."""
    text, out = re.sub(r'//[^\n]*', '', tree.read(HELD_OUT_RS)), []
    for name in ('SPENT', 'WHOLE_AS_FOUND'):
        found = re.findall(r'\bconst ' + name + r':\s*&\[&Battery\]\s*=\s*&\[([^\]]*)\];', text)
        if len(found) != 1:
            raise Refused(f'cannot read {name} from {HELD_OUT_RS}{tree.where()}: {len(found)} found')
        out += [e.strip().lstrip('&').rsplit('::', 1)[-1] for e in found[0].split(',') if e.strip()]
    return out


def unspent(tree):
    """`{module: [the line `SPENT` takes, …]}` of the batteries the headline
    does not fold yet, spelt as the list spells every other: what the first
    leaf off each adds (`brief.spent_lines`)."""
    out, on = {}, folded(tree)
    for name, _, module in battery_scores(tree):
        if name not in on:
            out.setdefault(module, []).append(f'    &{"" if module == "held_out" else f"super::{module}::"}{name},')
    return out


# ---- the newest battery's successor (the pass of 2026-12-23, second) ----

BATTERY_GUARDS = ('a_battery_past_its_trigger_has_its_successor_in_the_queue', 'a_free_seat_takes_the_successor')


def battery_scores(tree):
    """`[(battery, its scores, its module)]` of `held_out.rs`' `BATTERIES`, in its order:
    each name followed to its file (`super::<module>::NAME` is that module's
    beside it) and its `scores:` constant read there."""
    if tree.batteries is not None:
        return tree.batteries
    text = re.sub(r'//[^\n]*', '', tree.read(HELD_OUT_RS))
    found = re.findall(r'\bconst BATTERIES:\s*&\[&Battery\]\s*=\s*&\[([^\]]*)\];', text)
    if len(found) != 1:
        raise Refused(f'cannot read BATTERIES from {HELD_OUT_RS}{tree.where()}: {len(found)} found')
    out = []
    for path in (e.strip().lstrip('&').split('::') for e in found[0].split(',') if e.strip()):
        rel = HELD_OUT_RS if len(path) == 1 else HELD_OUT_RS.replace('held_out.rs', f'{path[-2]}.rs')
        named = re.findall(r'\bconst ' + path[-1] + r':\s*(?:\w+::)*Battery\s*=\s*(?:\w+::)*Battery\s*\{[^}]*?'
                           r'\bscores:\s*&(\w+),', tree.read(rel))
        if len(named) != 1:
            raise Refused(f"cannot read {path[-1]}'s scores from {rel}{tree.where()}: {len(named)} found")
        out.append((path[-1], tree.const(rel, named[0])[0], Path(rel).stem))
    tree.batteries = out
    return out


def row_whole(pin):
    """`held_out.rs`' `whole_now` of one row's `FirstScore`."""
    s = pin['moved'] or pin['found']
    return not s['first'] and s['agreed'] == [s['states']] * 12


def battery_refusals(text, tree):
    """`held_out.rs`' `BATTERY_GUARDS`: the newest battery at `SUCCESSOR_AT`
    rows whole has its successor's item, and while the open rows are fewer
    than `PARITY_SEATS` that item is not `unseated`."""
    trigger_at, seat_at = (rust_fn(tree, HELD_OUT_RS, name)[1] for name in BATTERY_GUARDS)
    owed, owed_at = rust_fn(tree, HELD_OUT_RS, 'successor_owed')
    seat, seats_at = rust_fn(tree, HELD_OUT_RS, 'successor_unseated')
    title = literal(owed, r'l\.contains\(&format!\(STR\)\)', "the item's title", owed_at, tree)
    head = literal(seat, r'let head = format!\(STR\)', "the item's title", seats_at, tree)
    mark = literal(seat, r'\.any\(\|l\| l\.contains\(STR\)\)', "the item's mark", seats_at, tree)
    (trigger, _), (seats, _), (ordinals, _) = (
        tree.const(HELD_OUT_RS, name) for name in ('SUCCESSOR_AT', 'PARITY_SEATS', 'ORDINALS'))
    batteries, lines, out = battery_scores(tree), rust_lines(text), []
    if len(batteries) >= len(ordinals):
        return []
    following = ordinals[len(batteries)]
    newest = sum(row_whole(p) for p in batteries[-1][1] if p is not None)
    if newest >= trigger and not any(title.replace('{next}', following) in line for line in lines):
        out.append(f'the newest battery ({batteries[-1][0]}) reads {newest} rows whole against SUCCESSOR_AT = {trigger}, '
                   f'and docs/QUEUE.md books no item titled `Parity held out, {following}`: '
                   f'{BATTERY_GUARDS[0]} ({trigger_at}{tree.where()}) reds the gate on it. Mint it in this booking')
    # A row parted on any line is an open row.
    opened = sum(1 for _, rows, _ in batteries for p in rows if p is not None and (p['moved'] or p['found'])['first'])
    at = next((i for i, line in enumerate(lines) if head.replace('{next}', following) in line), None)
    if opened < seats and at is not None:
        end = next((i for i in range(at, len(lines)) if not lines[i].strip()), len(lines))
        if any(mark in line for line in lines[at:end]):
            out.append(f'docs/QUEUE.md:{at + 1} books `Parity held out, {following}` `{mark}` beside {opened} open '
                       f'row{"" if opened == 1 else "s"} for {seats} parity seats: {BATTERY_GUARDS[1]} '
                       f'({seat_at}{tree.where()}) reds the gate on it. Seat it')
    return out


# ---- the packets' census (the pass of 2026-12-24) ----

# The tables in `CENSUS`' order: the held stand in their macros' calls.
PACKET_TABLES = ('held_packets!', 'held_chapters!', 'held_melees!', 'MINTED', 'TAKES_HELD', 'NOT_HELD')


def packet_tables(tree):
    """`{table: [run, ...]}` of `packets.rs`, each of `PACKET_TABLES`. A
    macro's call is read by its `("name", frame)` pairs; `CENSUS` counts
    them, so a pair this missed is refused there."""
    text, out = tree.read(PACKETS_RS), {}
    for name in PACKET_TABLES:
        if not name.endswith('!'):
            v = tree.const(PACKETS_RS, name)[0]
            out[name] = [v[0]] if type(v) is tuple else [row[0] for row in v]
            continue
        found = re.findall(r'(?ms)^' + name + r' \{\n(.*?)^\}', text)
        if len(found) != 1:
            raise Refused(f'cannot read {name} from {PACKETS_RS}{tree.where()}: it is called {len(found)} times')
        out[name] = re.findall(r'\(\s*"([^"]+)"\s*,\s*[\d_]+\s*,?\s*\)', re.sub(r'//[^\n]*', '', found[0]))
    return out


def headed_runs(text):
    """`corpus.rs`' `Ledger::parse`: every run token in a `## ` heading's
    subject, the text before its first dash."""
    return {token for line in rust_lines(text) if line.startswith('## ')
            for token in re.findall(r'(?<![A-Za-z0-9])run[0-9]+[a-z]*', line[3:].split(' \u2014 ')[0])}


def packet_refusals(tree):
    """`packets.rs`' `PACKET_GUARD`: the tables name each run once and count
    to `CENSUS`, and the packets under `RON_GOLDEN_DIR` (`~/ron-golden`)
    that `corpus.rs` puts in this tree (a run from `RUNS_HEADED_FROM` on is
    in it when `docs/RUNS.md` heads it) are exactly theirs and
    `MINTED_PACKETS`'. With no archive on this machine it says so and holds
    the tables alone, as the guard does. The packets are the disk's of
    today, under `--rev` too."""
    body, at = rust_fn(tree, PACKETS_RS, PACKET_GUARD)
    kept = literal(body, r'format!\("\{\}((?:\\.|[^"\\])*)", std::env::var\("HOME"\)', "the archive's path", at, tree)
    layout, layout_at = rust_fn(tree, CORPUS_RS, 'is_packet')
    maps = literal(layout, r'\.starts_with\(STR\)', "a packet's directory", layout_at, tree)
    snapshot = literal(layout, r'\.join\(STR\)', "a packet's file", layout_at, tree)
    tables = packet_tables(tree)
    census, census_at = tree.const(PACKETS_RS, 'CENSUS')
    named = [run for runs in tables.values() for run in runs]
    out = [f'{PACKETS_RS}{tree.where()} names {run} twice: {PACKET_GUARD} ({at}) reds the gate on it'
           for run in sorted({r for r in named if named.count(r) > 1})]
    counted = (len(named), *map(len, tables.values()))
    if counted != census:
        out.append(f'the packets\' tables count {counted} and CENSUS ({census_at}{tree.where()}) says {census}: '
                   f'{PACKET_GUARD} ({at}) reds the gate on it')
    root = Path(os.environ.get('RON_GOLDEN_DIR', os.environ.get('HOME', '') + kept))
    if not root.is_dir():
        tree.notes.append(f'no {root} (RON_GOLDEN_DIR): the packets on disk are not checked against {PACKETS_RS}\'s '
                          f'tables ({PACKET_GUARD} skips its disk\'s half too), and it refuses nothing for them')
        tree.unheld.append('the packets on disk')
        return out
    headed, (first, _) = headed_runs(tree.read(RUNS_MD)), tree.const(CORPUS_RS, 'RUNS_HEADED_FROM')

    def in_tree(name):
        m = re.match(r'(?:gamelog-|rontrace-)?(run([0-9]+)[a-z]*)', name)
        return not m or int(m.group(2)) < first or m.group(1) in headed
    disk = {d.name for d in root.iterdir() if d.is_dir() and in_tree(d.name)
            and any((m / snapshot).is_file() for m in d.glob(f'{maps}*'))}
    minted = {row[0] for row in tree.const(FRAMES_RS, 'MINTED_PACKETS')[0]}
    _, table_at = tree.const(PACKETS_RS, 'NOT_HELD')
    for run in sorted(disk - minted - set(named)):
        out.append(f'{run}\'s packet ({root / run}) is filed and no table of {PACKETS_RS}{tree.where()} names it: '
                   f'{PACKET_GUARD} ({at}) reds the gate on it. Add its row, `("{run}", <logger frame>, "<why>")`, to '
                   f'NOT_HELD ({table_at}), or to the table of the walk that holds it, and count it in CENSUS '
                   f'({census_at}) and the queue\'s `Checksum:` line')
    for run in sorted((minted | set(named)) - disk):
        where = 'MINTED_PACKETS' if run in minted else next(t for t, runs in tables.items() if run in runs)
        out.append(f'{where}{tree.where()} names {run}, and {root} holds no packet of it that this tree files '
                   f'(`{maps}*/{snapshot}`, and a `## {run}` section in {RUNS_MD}): {PACKET_GUARD} ({at}) reds '
                   f'the gate on it')
    return out


def folds(tree):
    """The batteries that joined the headline since the last booking."""
    if not tree.moved(HELD_OUT_RS):
        return []
    was = folded(Tree(tree.root, tree.base()))
    return [name for name in folded(tree) if name not in was]


def fold_list(names):
    return (f'{", ".join(names)} folds onto the headline, and a fold is four writes: SPENT (or WHOLE_AS_FOUND) in '
            f'{HELD_OUT_RS}; the queue\'s `Parity:` line; ~/ron-golden/order-handlers.tsv (tools/trace/handlers.py, '
            f'where a take is owed); the pin ENTERED in {HANDLERS_RS}, which '
            f'`{" ".join(HANDLERS_COMMAND)}` reads')


def gate_tuple(tree, name):
    """A tuple of strings `release_gate.py` assigns `name`; None where the
    tree's copy assigns it nowhere."""
    src = tree.read(GATE_PY)
    if (src, name) in TUPLES:
        return TUPLES[src, name]
    try:
        found = [n.value for n in ast.parse(src).body if isinstance(n, ast.Assign)
                 and any(isinstance(t, ast.Name) and t.id == name for t in n.targets)]
        if not found:
            TUPLES[src, name] = None
            return None
        if len(found) != 1:
            raise ValueError(f'it is assigned {len(found)} times')
        value = ast.literal_eval(found[0])
        if not isinstance(value, tuple) or not all(isinstance(v, str) for v in value):
            raise ValueError('it is not a tuple of strings')
        TUPLES[src, name] = value
        return value
    except (SyntaxError, ValueError) as e:
        raise Refused(f'cannot read {name} from {GATE_PY}{tree.where()}: {e}')


def battery_rows(tree):
    """`{module: {row: whole}}` of every battery module whose score entries
    each stand under a `// runNNNN: row R` line of their own; a row no take
    has scored is not whole. A module of older spelling is left out."""
    out = {}
    for name, rows, module in battery_scores(tree):
        keyed = re.findall(r'(?m)^    // run\w+: row (\d+)\n    (?:Some\(|None,)', tree.read(HELD_OUT_RS.replace(
            'held_out.rs', f'{module}.rs')))
        if len(keyed) == len(rows):
            out[module] = {int(n): p is not None and row_whole(p) for n, p in zip(keyed, rows)}
    return out


def row_partings(tree):
    """`{row: (its scored take, the first state it parts on)}` of every open
    row a take has scored, off the entries [`battery_rows`] reads: as moved,
    else as found."""
    out = {}
    for _, rows, module in battery_scores(tree):
        keyed = re.findall(r'(?m)^    // (run\w+): row (\d+)\n    (?:Some\(|None,)', tree.read(HELD_OUT_RS.replace(
            'held_out.rs', f'{module}.rs')))
        for (run, n), pin in zip(keyed, rows) if len(keyed) == len(rows) else ():
            first = [at[0] for _, at in (pin['moved'] or pin['found'])['first']] if pin and not row_whole(pin) else []
            if first:
                out[int(n)] = (run, min(first))
    return out


def tuple_lines(text, name, entry):
    """`(the line `entry` stands on, the last line of the entries closed at
    an item)` in the tuple `name` of `release_gate.py`'s text, from 1; None
    for one it does not hold."""
    lines = text.split('\n')
    top = next((i for i, line in enumerate(lines) if line.startswith(f'{name} = (')), None)
    if top is None:
        return None, None
    end = next((i for i in range(top, len(lines)) if lines[i].startswith(')')), len(lines))
    at = next((i + 1 for i in range(top, end) if lines[i].strip().startswith(f"'{entry}'")), None)
    closed = max((i + 1 for i in range(top, end) if '# closed at item' in lines[i]), default=None)
    return at, closed


def left_behind(tree, also):
    """What a booking's commit would still owe the lists where the move
    stands in the tree alone: `kept_closed` of the last commit, while
    `release_gate.py` is changed since it and not among `also`."""
    if any(p.resolve() == (tree.root / GATE_PY).resolve() for p in also):
        return []
    if git(tree.root, 'diff', '--quiet', 'HEAD', '--', GATE_PY).returncode != 1:
        return []
    return [f'{line}. The tree has the move and this commit would not' for line in kept_closed(Tree(tree.root, 'HEAD'))]


def kept_closed(tree, whole=()):
    """What a closed battery still owes the gate's lists: a module whose
    batteries read every row whole leaves `TIER1_KEPT_HELD_OUT_MODULES` for
    `TIER1_CLOSED_HELD_OUT_PREFIXES`, but for those `TIER1_KEPT_CLOSED`
    keeps (this script's own copy's, for a tree from before that name).
    `whole` is rows to read as whole: what a close would owe, for the brief
    of the lane that may bring it (`brief.close_lines`), whose write it is
    and no booking's."""
    lists = {name: gate_tuple(tree, name) for name in ('TIER1_KEPT_HELD_OUT_MODULES', 'TIER1_CLOSED_HELD_OUT_PREFIXES')}
    for name, value in lists.items():
        if value is None:
            raise Refused(f'cannot read {name} from {GATE_PY}{tree.where()}: it is assigned nowhere')
    kept, closed = lists.values()
    stay = gate_tuple(tree, 'TIER1_KEPT_CLOSED')
    if stay is None:
        stay = gate_tuple(Tree(), 'TIER1_KEPT_CLOSED') or ()
    modules, out = {}, []
    for name, rows, module in battery_scores(tree):
        modules.setdefault(module, []).append((name, rows))
    for module, held in modules.items():
        prefix = f'diff::{module}::tests::'
        if module in stay or (module not in kept and prefix in closed):
            continue
        numbered = battery_rows(tree).get(module, {}) if whole else {}
        if (all(p is not None and row_whole(p) for _, rows in held for p in rows)
                or (numbered and all(w or n in whole for n, w in numbered.items()))):
            n = sum(len(rows) for _, rows in held)
            src = tree.read(GATE_PY)
            off = tuple_lines(src, 'TIER1_KEPT_HELD_OUT_MODULES', module)[0]
            after = tuple_lines(src, 'TIER1_CLOSED_HELD_OUT_PREFIXES', prefix)[1]
            out.append(f'{", ".join(name for name, _ in held)} reads {n} of {n} rows whole, and a closed battery owes the '
                       f"gate's lists a write: in {GATE_PY}{tree.where()}, take '{module}' off "
                       f"TIER1_KEPT_HELD_OUT_MODULES{f' ({GATE_PY}:{off})' if off else ''} and put '{prefix}' on "
                       f"TIER1_CLOSED_HELD_OUT_PREFIXES{f', after {GATE_PY}:{after}' if after else ''}, or every "
                       'tier-1 gate plays its games again' + ('' if whole else f' (a booking carries it: --also {GATE_PY})'))
    return out


def run_handlers(root):
    """`(exit, output)` of the pin's test in the tree at `root`."""
    got = subprocess.run(HANDLERS_COMMAND, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    return got.returncode, got.stdout


def fold_refusals(tree):
    code, said = run_handlers(tree.root)
    lines = [line.strip() for line in said.splitlines() if line.strip()]
    if code == 0:
        tree.notes += [line for line in lines if line.startswith('skipping: ')]
        return []
    at = next((i for i, line in enumerate(lines) if ' panicked at ' in line), None)
    why = ' '.join(lines[at:at + 2]) if at is not None else (lines or ['no output'])[-1]
    return [f'the fold\'s pin is owed: {HANDLERS_TEST} exited {code}: {why[:600]}']


def refusals(text, tree):
    """What the paperwork guards would refuse in the queue `text`, against
    the bounds and pins `tree` holds: `[]` when nothing. Raises `Refused`
    when a bound or pin cannot be read."""
    return (item_refusals(text, tree) + byte_refusals(text, tree) + section_refusals(text, tree)
            + line_refusals(text, tree)
            + fidelity_refusals(text, tree) + run_refusals(text, tree) + merge_pin_refusals(text, tree)
            + decision_refusals(tree) + capture_refusals(text, tree) + export_refusals(text, tree)
            + battery_refusals(text, tree) + area_refusals(text, tree) + packet_refusals(tree) + ledger_refusals(tree) + blind_refusals(text, tree))


# ---- the live areas' sentence (the pass of 2026-12-27) ----

AREAS_GUARD = 'the_areas_sentence_is_the_table_s'
AREAS_DOC, AREAS_SAID = 'docs/CLIENT_INPUT.md', ('docs/TRACKS.md', 'docs/QUEUE.md')


def area_states(tree):
    """`docs_guard.rs`' `area_states`: section 145.5's rows by `AREA_STATES`."""
    states, _ = tree.const(GUARD, 'AREA_STATES')
    _, _, section = tree.read(AREAS_DOC).partition('\n### 145.5 ')
    lines = rust_lines(section.split('\n## ')[0])
    head = next((i for i, line in enumerate(lines) if line.startswith('| # | area |')), None)
    if head is None:
        raise Refused(f'cannot read section 145.5 of {AREAS_DOC}{tree.where()}: no `| # | area |` table')
    counts = [0] * len(states)
    for n, row in enumerate(itertools.takewhile(lambda line: line.startswith('|'), lines[head + 2:]), 1):
        cells = [c.strip() for c in row.split('|')]
        if len(cells) != 6 or cells[1] != str(n):
            raise Refused(f'cannot read section 145.5 of {AREAS_DOC}{tree.where()}: expected area {n} in four cells: {row}')
        if cells[3] not in states:
            raise Refused(f'cannot read section 145.5 of {AREAS_DOC}{tree.where()}: unknown state in {row}')
        counts[states.index(cells[3])] += 1
    return counts


def area_sentences(text, form):
    """`docs_guard.rs`' `area_sentences`: every sentence of `form` in a text,
    its bold marks and line breaks aside, as its numbers."""
    words, form, out = text.replace('**', '').split(), form.split(), []
    for i in range(len(words) - len(form) + 1):
        said = []
        for word, want in zip(words[i:], form):
            if want == '_':
                n = rust_int(word.lstrip('('), signed=False)
                if n is None:
                    break
                said.append(n)
            elif word.rstrip('.,;)') != want.rstrip(';'):
                break
        else:
            out.append(said)
    return out


def area_refusals(text, tree):
    """`AREAS_GUARD`: the queue and the tracks each say the live areas once,
    as section 145.5's table counts them. A tree from before the guard owes
    nothing."""
    if f'fn {AREAS_GUARD}(' not in tree.read(GUARD):
        return []
    body, at = rust_fn(tree, GUARD, AREAS_GUARD)
    reader, reader_at = rust_fn(tree, GUARD, 'area_sentences')
    form = literal(reader, r'let form = STR', "the sentence's form", reader_at, tree)
    floor = re.findall(r'live >= (\d+)', body)
    if len(floor) != 1 or form.count('_') != 4:
        raise Refused(f'cannot read {AREAS_GUARD} from {at}{tree.where()}: the guard changed, and this reading with it')
    drawn, unseen, takes, acts = area_states(tree)
    live = drawn + unseen + takes + acts
    if live < int(floor[0]):
        return [f"section 145.5's table in {AREAS_DOC}{tree.where()} reads {live} areas, under {floor[0]} ({AREAS_GUARD}, {at})"]
    want = [drawn, live, takes, acts]
    wrong = [(name, said) for name in AREAS_SAID
             if (said := area_sentences(text if name == AREAS_SAID[1] else tree.read(name), form)) != [want]]
    if not wrong:
        return []
    numbers_in = iter(want)
    owed = re.sub('_', lambda _: str(next(numbers_in)), form)
    return [f"section 145.5's table in {AREAS_DOC}{tree.where()} counts {want}, and the booking owes the sentence "
            f'`{owed}`, once, in ' + ' and '.join(f'{name} (it says {said or "none"})' for name, said in wrong)
            + f': {AREAS_GUARD} ({at}) reds the gate on it' + (
                '; --also carries docs/TRACKS.md' if any(name == AREAS_SAID[0] for name, _ in wrong) else '')]


# ---- an item's own section (the same pass) ----

POOL_GUARD = 'a_track_s_stub_pool_holds_two_unassigned_sections'
# On these tracks a landing writes its section in a stub's place. A client
# item amends the section it names (5681 to 5686 each did), so there a
# heading that names another item is no slip.
OWN_SECTION_TRACKS = ('AI', 'rules', 'parity')
ITEM_PARENTHESIS = re.compile(r'\d+\. \*\*.*?\*\* ?\(([^)]*)\)')
SECTIONS_NAMED = r'\b{name} ((?:§\d+(?:\.\d+)*(?:, (?=§)| and (?=§))?)+)(, amended in place)?'


def items_named(text):
    """The numbers after each `item ` or `items ` of a text."""
    return {int(n) for run in re.findall(r'\bitems? (\d{3,5}(?:(?:, | and |, and )\d{3,5})*)', text, re.I)
            for n in re.findall(r'\d+', run)}


def own_section_refusals(text, tree, only=None):
    """An item's first parenthesis names a document's section as its own
    (`RECGAME §278`): in a document with a stub pool, that is a free stub, the
    section its own landing wrote, or one whose heading names nobody. Refused:
    a section headed by another item, on `OWN_SECTION_TRACKS` and without
    `, amended in place` after it; a stub another live item names, or whose
    body names another's; a number the document has not. `only` is the items a
    booking mints or rewrites; every item without it."""
    pool, at = rust_fn(tree, GUARD, POOL_GUARD)
    tracks = dict(re.findall(r'\("(\w+)\.md", "(\w+)"\)', pool))
    mark = literal(pool, r'let mark = format!\(STR\)', "a stub's mark", at, tree)
    if not tracks:
        raise Refused(f'cannot read the pools from {POOL_GUARD} ({at}{tree.where()}): the guard changed')
    named = []  # (item, document, section, amended), in the queue's order
    for n, paragraph in items(text).items():
        inside = ITEM_PARENTHESIS.match(' '.join(paragraph.split()))
        for name in tracks if inside else ():
            for m in re.finditer(SECTIONS_NAMED.format(name=name), inside.group(1)):
                named += [(n, name, int(s), bool(m.group(2))) for s in re.findall(r'§(\d+)(?![\d.]*\d)', m.group(1))]
    out, read = [], {}
    for n, name, section, amended in named:
        if amended or (only is not None and n not in only):
            continue
        if name not in read:
            parts = re.split(r'(?m)^## (?=\d+\. )', tree.read(f'docs/{name}.md'))[1:]
            read[name] = {int(p.partition('. ')[0]): p.partition('\n')[::2] for p in parts}
        have, stub = read[name], mark.replace('{track}', tracks[name])
        heading, body = have.get(section, (None, ''))
        others = [o for o, d, s, _ in named if (d, s) == (name, section) and o != n]
        if heading is None:
            why = f'docs/{name}.md has no section {section}'
        elif stub in heading:
            # A booking is refused for its own item; `--check` for the later of the two.
            order = list(items(text))
            taken = [o for o in others if only is not None or order.index(o) < order.index(n)]
            holder = taken or sorted(items_named(body) - {n})
            why = f"it is item {holder[0]}'s already" if holder else None
        else:
            holders = items_named(heading)
            why = (f'item {min(holders)} holds it (`{heading[:72]}`)'
                   if holders and n not in holders and tracks[name] in OWN_SECTION_TRACKS else None)
        if why is None:
            continue
        used = {s for _, d, s, _ in named if d == name}
        # The handoff's `Pools:` clause: `RECGAME §98–§281, §98 to §279 assigned`. A stub left behind in the assigned
        # range (§115, §192) is no lane's next.
        pools = re.search(rf'\bPools: .*?\b{name} §\d+–§\d+(?:, §\d+ to §(\d+) assigned)?', text)
        past = int(pools.group(1) or 0) if pools else 0
        free = [s for s, (h, b) in sorted(have.items())
                if stub in h and s > past and s not in used and not items_named(b)]
        out.append(f"item {n} names {name} §{section} as its own, and {why}{tree.where()}: "
                   + (f'the next free stub is §{free[0]} (free: {", ".join(f"§{s}" for s in free)})'
                      if free else f'docs/{name}.md has no free stub ({POOL_GUARD}, {at})')
                   + (f'; an item that amends it says `{name} §{section}, amended in place`' if heading and stub not in heading else ''))
    return out


def git(cwd, *argv):
    return subprocess.run(['git', *argv], cwd=cwd, capture_output=True, text=True)


def tracked(queue):
    """Whether git tracks the queue file: a booking of it is a commit."""
    return git(queue.parent, 'ls-files', '--error-unmatch', '--', queue.name).returncode == 0


def claim_refusal(message, leaving):
    """Why a commit's subject does not claim exactly the items that leave,
    or None. The subject is read as `tranche.py` and `gates.py` read it."""
    import tranche
    subject = message.split('\n', 1)[0]
    claimed = sorted(set(tranche.booked_items([subject])))
    if not subject.startswith('Book ') or claimed != sorted(leaving):
        return f'the subject {subject!r} claims {claimed}, and the items that leave are {sorted(leaving)}'
    return None


def commit(queue, out, message, also=()):
    """Write the queue and commit it with `also`, or leave both as they
    were. Returns the lines to print; raises `Refused`."""
    was, cwd = queue.read_text(), queue.parent
    paths = [str(queue.resolve()), *(str(p.resolve()) for p in also)]
    queue.write_text(out)
    steps = ([['add', '--', *paths[1:]]] if also else []) + [['commit', '-q', '-m', message, '--only', '--', *paths]]
    for step in steps:
        done = git(cwd, *step)
        if done.returncode != 0:
            queue.write_text(was)
            raise Refused(f'`git {step[0]}` exited {done.returncode}, the queue put back: '
                          f'{(done.stderr or done.stdout).strip()}')
    lines = ['committed ' + git(cwd, 'log', '-1', '--format=%h %s').stdout.strip()]
    left = git(cwd, 'diff', '--name-only', 'HEAD').stdout.split('\n')
    if any(left):
        lines.append('changed and not in it: ' + ', '.join(p for p in left if p))
    return lines


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('old', type=int, nargs='*', help='the item that leaves, or several in one commit')
    ap.add_argument('--with', dest='successors', type=Path, help='a file of the items that take its place')
    where = ap.add_mutually_exclusive_group()
    where.add_argument('--after', type=int, help='stand the successors after this item')
    where.add_argument('--before', type=int, help='stand the successors before this item')
    ap.add_argument('--line', nargs=2, action='append', default=[], metavar=('OLD', 'NEW'),
                    help='replace words that stand exactly once in the file')
    ap.add_argument('--queue', type=Path, help="the queue (default docs/QUEUE.md; under --rev, the commit's)")
    ap.add_argument('--tree', type=Path, default=ROOT, help='the tree whose Rust holds the bounds and pins')
    ap.add_argument('--message', '-m', action='append', default=[],
                    help="the booking commit's message, a paragraph each: `Book <the items that leave>: …`")
    ap.add_argument('--also', type=Path, action='append', default=[],
                    help='another file of the booking, committed with the queue')
    ap.add_argument('--strikes-differ', metavar='WHY',
                    help='book though the ledger is not down by the rows the item says it strikes, and why')
    ap.add_argument('--under-a-gate', metavar='WHY',
                    help='book though the landing changes a file a lane at its gate changes too, and why')
    ap.add_argument('--before-merge', action='store_true',
                    help="book nothing: ask whether the items' branches, merged now, move a file under a lane's gate")
    ap.add_argument('--dry-run', action='store_true')
    ap.add_argument('--check', action='store_true',
                    help='book nothing: hold the queue as it stands to the bounds and the pins')
    ap.add_argument('--rev', help='with --check: read the tree, and the queue unless --queue, at this commit')
    args = ap.parse_args(argv)
    if args.check == bool(args.old):
        ap.error('name the item that leaves, or --check, and not both')
    if args.rev and not args.check:
        ap.error('--rev reads a commit, which is never booked into: it goes with --check')
    tree = Tree(args.tree, args.rev)
    try:
        if args.before_merge:
            refused, notes = under_a_gate(tree, [landing_of(tree, n) for n in args.old], args.old)
            for said in notes + [f'refuses: {said}' for said in refused]:
                print(f'book.py: {said}', file=sys.stderr)
            if not refused:
                print(f'no lane at its gate changes a file of {" or ".join(f"att-{n}" for n in args.old)}')
            return 2 if refused else 0
        if args.queue is None and args.rev:
            text = tree.read('docs/QUEUE.md')
        else:
            args.queue = args.queue or args.tree / 'docs' / 'QUEUE.md'
            text = args.queue.read_text()
        out, message = text, '\n\n'.join(args.message)
        commits = not args.check and not args.dry_run and tracked(args.queue)
        if not args.check:
            if commits and not message:
                raise Refused(f'{args.queue} is tracked, and a booking is its commit: give --message '
                              f"'Book {' and '.join(map(str, args.old))}: …' (--dry-run shows the edit alone)")
            if (message or args.also) and not commits and not args.dry_run:
                raise Refused(f'git does not track {args.queue}, so there is no commit for --message or --also')
            if message and (why := claim_refusal(message, args.old)):
                raise Refused(why)
            for n in args.old[1:]:
                out = book(out, n)
            out = book(out, args.old[0], args.successors.read_text() if args.successors else '',
                       args.after, args.before, args.line)
        problems = refusals(out, tree)
        if not args.check:
            strikes = strike_refusals(text, args.old, tree) + built_refusals(args.old, tree)
            if strikes and (args.strikes_differ or '').strip():
                tree.notes += [f'{said}: booked, --strikes-differ {args.strikes_differ.strip()!r}' for said in strikes]
            else:
                problems += strikes
            landing = [(n, f'{sha}^1', sha) for sha, n in merged_lanes(tree) if n in args.old]
            under, notes = under_a_gate(tree, landing, args.old)
            tree.notes += notes
            if under and (args.under_a_gate or '').strip():
                tree.notes += [f'{said}: booked, --under-a-gate {args.under_a_gate.strip()!r}' for said in under]
            else:
                problems += under
            was, now = items(text), items(out)
            problems += own_section_refusals(out, tree, {n for n in now if now[n] != was.get(n)})
        elif not args.rev:
            problems += own_section_refusals(out, tree)
        owed = kept_closed(tree)
        if args.check and tree.base():
            tree.notes += built_refusals(sorted({n for _, n in merged_lanes(tree, tree.base())}), tree)
        if commits and not owed:
            owed = left_behind(tree, args.also)
        if args.rev:
            tree.notes += owed
        else:
            problems += owed
        joined = folds(tree)
        if joined:
            print(f'book.py: {fold_list(joined)}', file=sys.stderr, flush=True)
            if args.check and not args.rev:
                problems += fold_refusals(tree)
    except (Refused, OSError) as e:
        print(f'book.py refuses: {e}', file=sys.stderr)
        if not args.check:
            print('nothing written, nothing committed', file=sys.stderr)
        return 2
    for note in tree.notes:
        print(f'book.py: {note}', file=sys.stderr)
    if problems:
        for p in problems:
            print(f'book.py refuses: {p}', file=sys.stderr)
        print('the queue as it stands would be refused' if args.check
              else 'nothing written, nothing committed', file=sys.stderr)
        return 2
    if args.check:
        print(f'{len(numbers(text))} items; the bounds, the pins and the guards\' readings hold{tree.where()} '
              f'({", ".join(checked_lines(text, tree)) or "no scoreboard line"} read; the runs, the merge pins, '
              f'the decisions\' index, the live areas, {"" if args.rev else "the items own sections, "}the captures, the battery\'s successor, the closed batteries, the packets on disk, the export\'s names and the blind list held'
              f'{", but not " + " or ".join(tree.unheld) if tree.unheld else ""})')
        return 0
    said = []
    if commits:
        try:
            said = commit(args.queue, out, message, args.also)
            import handover
            said += filter(None, [handover.booking_line(handover.own_ctx())])
        except (Refused, OSError) as e:
            print(f'book.py refuses: {e}\nnothing written, nothing committed', file=sys.stderr)
            return 2
    elif not args.dry_run:
        args.queue.write_text(out)
    for n, a, _ in spans(out):
        print(out[a:out.find('\n', a)][:96])
    print(f'{len(numbers(text))} items before, {len(numbers(out))} after' + (' (dry run)' if args.dry_run else ''))
    for line in said:
        print(line)
    return 0


if __name__ == '__main__':
    sys.exit(main())
