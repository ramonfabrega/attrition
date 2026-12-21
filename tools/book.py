#!/usr/bin/env python3
"""book.py — a booking's edit to `docs/QUEUE.md`: one item leaves, its
successors stand where they are told, a scoreboard line's words change, and
no other item's paragraph moves by a byte.

    python3 tools/book.py 4728 --with next.md --after 4693 \\
        --line '4288 whole 3690 whole now' '4288 whole 3739 whole now'
    python3 tools/book.py 4690                  # the item leaves, nothing takes its place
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
  tree's tuple, evaluated); the refusal names the item, the row and the pin;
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

Every bound and pin is read from the Rust that defines it, by `Tree.const`,
never copied here, and every guard's word from the guard's own source; one
that cannot be read refuses the booking rather than falling back to a
number, so a tree from before a guard existed (the merge pins' before
`ff9817cc6`) is refused as unreadable. `--check` holds the queue as it
stands to the same without booking (`--rev <commit>` reads the queue and
the tree at a commit: `python3 tools/book.py --check --rev ec15b46e0^`
replays the first slip, `--rev 62368cc8f^` the merge pins). What it does
not hold: `QUEUE_SECTIONS`' line pins, the handoff's length, the batteries'
and the floors' lines, a section the queue lacks, the documents'
`name@address` citations (`every_cited_address_names_its_function`), the
other guards that read `docs/DECISIONS.md` or the specifications, and the
capture ledger's keys, which are this port's own (each checked to stand in
the guard); the guards still read those. A slip written somewhere other
than the queue or `docs/DECISIONS.md` (a lane's brief, a journal: `View::
boxed_item` stood in no committed queue) is not its to see.

It does not commit, mint a number, or know the seats' order: the guard
(`the_handoff_s_unseated_rows_stand_in_the_seats_order`) and
`queueledger.py` still read the file, and `tools/guard.sh the_handoff_s`
is the reflex after it.
"""
import argparse
import ast
import os
import re
import shlex
import subprocess
import sys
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
FLOORS_RS = 'crates/rondata/src/diff/floors.rs'
FREE_TESTS_RS = 'crates/rondata/src/free/tests.rs'
AGES_RS = 'crates/rondata/src/free/ages.rs'
ARTDATA_RS = 'crates/rondata/src/artdata.rs'
START_RS = 'crates/rondata/src/diff/start.rs'
LOBBY_RS = 'crates/rondata/src/lobby.rs'

TOKEN = re.compile(r'(?P<skip>\s+|//[^\n]*|/\*.*?\*/)|(?P<str>"(?:\\.|[^"\\])*")'
                   r'|(?P<int>\d[\d_]*(?:usize|isize|[iu](?:8|16|32|64|128))?)'
                   r'|(?P<name>[A-Za-z_]\w*(?:::[A-Za-z_]\w*)*)|(?P<punct>[()\[\],+\-*.&;])', re.S)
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


class Expr:
    """A Rust constant expression of literals, tuples, arrays, `&`, `+ - *`,
    `.N`, `.len()`, `Some`/`None` and the names of the same file's
    constants. Anything else raises `ValueError`: a pin it cannot read is
    refused, never guessed."""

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
            else:
                raise ValueError(f'`.{t}` it does not read')
        return v

    def primary(self):
        kind, t = self.next()
        if kind == 'int':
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

    def seq(self, close):
        items, trailing = [], False
        while self.peek() != close:
            items.append(self.sum())
            trailing = False
            if self.peek() == ',':
                self.next()
                trailing = True
            elif self.peek() != close:
                raise ValueError(f'`,` or `{close}` expected, `{self.peek()}` read')
        self.take(close)
        return items, trailing


class Tree:
    """The Rust a booking is held to: the working tree under `root`, or the
    tree at git revision `rev`."""

    def __init__(self, root=ROOT, rev=None):
        self.root, self.rev = Path(root), rev
        self.texts = {}
        self.cited = []  # every constant read, `NAME (file:line)`, the ones it names first
        self.notes = []  # what a check could not read and so did not hold, said on every run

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
                got = subprocess.run(['git', 'show', f'{self.rev}:{rel}'], cwd=self.root,
                                     capture_output=True, text=True)
                if got.returncode:
                    raise Refused(f'cannot read {rel}{self.where()}: {got.stderr.strip()}')
                self.texts[rel] = got.stdout
        return self.texts[rel]

    def const(self, rel, name, seen=()):
        """`(value, 'file:line')` of `const NAME` in `rel`, its expression
        evaluated. Refused when the file defines it other than once or its
        expression is not one `Expr` reads."""
        if name in seen:
            raise Refused(f'cannot read {name} from {rel}{self.where()}: it is defined by itself')
        text = self.read(rel)
        heads = list(re.finditer(r'\bconst\s+' + re.escape(name) + r'\s*:[^=]*=', text))
        if len(heads) != 1:
            raise Refused(f'cannot read {name} from {rel}{self.where()}: '
                          f'it is defined {len(heads)} times, and a pin is read from one definition')
        at = f'{rel}:{text.count(chr(10), 0, heads[0].start()) + 1}'
        try:
            toks, depth, pos = [], 0, heads[0].end()
            while True:
                m = TOKEN.match(text, pos)
                if not m:
                    raise ValueError(f'unreadable at {text[pos:pos + 24]!r}')
                pos = m.end()
                kind, tok = m.lastgroup, m.group()
                if kind == 'skip':
                    continue
                if kind == 'punct' and tok in '([':
                    depth += 1
                elif kind == 'punct' and tok in ')]':
                    depth -= 1
                elif tok == ';' and depth == 0:
                    break
                toks.append((kind, tok))
            value = Expr(toks, lambda n: self.const(rel, n, seen + (name,))[0]).parse()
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


def checksum_line(pin):
    """`rondata::diff::floors::checksum_line`."""
    lines, of_lines = pin(CHECKSUM_RS, 'CHECKSUM_REPRODUCED')
    run, frame, _ = pin(CHECKSUM_RS, 'CHECKSUM_PACKET')
    state, of_state, size, of_size = pin(CHECKSUM_RS, 'CHECKSUM_STATE')
    packets, agree, counted = pin(PACKETS_RS, 'PACKETS_SCORE')
    on_disk = pin(PACKETS_RS, 'PACKETS_ON_DISK')
    return (f'Checksum: instrument {lines} of {of_lines} lines ({run} f{frame}) \u00b7 state {state} of {of_state} '
            f'lines, {size:,} of {of_size:,} bytes \u00b7 packets {packets} of {on_disk} \u00b7 lines {agree:,} '
            f'of {counted:,}'), None


def structure_line(pin):
    """`rondata::diff::floors::structure_line` of `STRUCTURE`, and
    `STRUCTURE_LINE_BEFORE_SHAPE` while it is `Some`."""
    parts = [f'{key} {tenths_k(n)}' if key in ('test-tails', 'sweep-lines') else f'{key} {n}'
             for key, n in pin(FLOORS_RS, 'STRUCTURE')]
    return 'Structure: ' + ' \u00b7 '.join(parts), pin(FLOORS_RS, 'STRUCTURE_LINE_BEFORE_SHAPE')


def renderer_line(pin):
    """`rondata::diff::floors::renderer_line`."""
    k, m = pin(FREE_TESTS_RS, 'RENDER_K'), pin(FREE_TESTS_RS, 'RENDER_M')
    frames, of_frames = pin(FREE_TESTS_RS, 'FRAMES_IN_REGISTER')
    pieces, of_pieces = pin(ARTDATA_RS, 'PIECES_DECODING')
    resolved, objects, lobbies = pin(AGES_RS, 'AGES_RESOLVED')
    return (f'Renderer: K {k} of M {m} \u00b7 frames {frames} of {of_frames} \u00b7 pieces {pieces} of {of_pieces} '
            f'\u00b7 resolved {resolved:,} of {objects:,} objects over {lobbies} lobbies'), None


def start_line(pin):
    """`rondata::diff::floors::start_line`."""
    where, word, length = pin(START_RS, 'START_WALKED')
    return (f'Start: {pin(START_RS, "START_BUILT")} of {pin(START_RS, "START_LOBBIES")} lobbies \u00b7 '
            f'{where} walked w{word} of {length // 1000},{length % 1000:03}'), None


def lobby_line(pin):
    """`rondata::diff::floors::lobby_line`."""
    lobbies = pin(START_RS, 'START_LOBBIES')
    return (f'Lobby: the page sets {pin(LOBBY_RS, "LOBBY_PAGE")} of {lobbies} lobbies \u00b7 starts '
            f'{pin(LOBBY_RS, "LOBBY_STARTS")} of {lobbies}, walked {pin(LOBBY_RS, "LOBBY_WALK")} frames \u00b7 '
            f'from the install alone {pin(LOBBY_RS, "LOBBY_FROM_INSTALL")} of {lobbies} \u00b7 a whole game on '
            f'{pin(LOBBY_RS, "LOBBY_WHOLE_GAMES")} of {len(pin(LOBBY_RS, "WHOLE_GAME_STYLES"))} maps'), None


# The scoreboard lines a booking is held to: each one's prefix and the
# rendering its Rust guard (`the_handoff_s_<name>_line_is_…`) compares it
# against. The renderings are pinned to the Rust's by
# `test_book.GatedQueue` on a tip gated whole.
SCORE_LINES = (
    ('Checksum:', checksum_line),
    ('Structure:', structure_line),
    ('Renderer:', renderer_line),
    ('Start:', start_line),
    ('Lobby:', lobby_line),
)


def score_line(text, prefix):
    """`(line number, line)` of the first line that starts `prefix`, its
    end trimmed, as the Rust guards find it; or None."""
    for i, line in enumerate(rust_lines(text)):
        if line.startswith(prefix):
            return i + 1, line.rstrip()
    return None


def checked_lines(text, tree):
    """The prefixes of `SCORE_LINES` the queue carries, each rendered."""
    out = []
    for prefix, render in SCORE_LINES:
        if score_line(text, prefix):
            render(Pins(tree))
            out.append(prefix)
    return out


def line_refusals(text, tree):
    out = []
    for prefix, render in SCORE_LINES:
        found = score_line(text, prefix)
        if found is None:
            continue
        n, said = found
        pin = Pins(tree)
        want, also = render(pin)
        if said == want or (also is not None and said == also):
            continue
        a, b = said.split(' \u00b7 '), want.split(' \u00b7 ')
        if len(a) == len(b):
            diff = '; '.join(f'it says `{x}` where the pins say `{y}`' for x, y in zip(a, b) if x != y)
        else:
            diff = f'it says `{said}` where the pins say `{want}`'
        out.append(f'docs/QUEUE.md:{n}, the `{prefix}` line, is not the tree\'s pins{tree.where()}: {diff} '
                   f'(read from {", ".join(pin.named)}). Move it: --line {shlex.quote(said)} {shlex.quote(want)}')
    return out


# ---- the guards' own readings (pass 1229) ----

GATE_PY = 'tools/release_gate.py'
GATE_TEST = 'tools/explore/test_release_gate.py'
ROWS_GUARD = 'test_every_open_row_in_the_queue_is_a_merge_pin'
ROWS_RULE = 'any(row in pin for pin in gate.MERGE_PINS)'
DECISIONS_MD = 'docs/DECISIONS.md'
DECISIONS_GUARD = 'every_decision_has_an_index_row'
CAPTURE_GUARD = 'a_capture_booked_on_a_map_cites_the_window_the_disk_holds'
EXPORT_GUARD = 'a_function_a_booking_names_is_in_the_export'
STR = r'"((?:\\.|[^"\\])*)"'
RUST_SKIP = re.compile(r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/|\'(?:\\u\{[0-9a-fA-F]+\}|\\.|[^\\\'])\'', re.S)


def rust_fn(tree, rel, name):
    """`(body, 'file:line')` of `fn name` in `rel`: its braces matched past
    strings, chars and comments. Refused unless the file defines it once."""
    text = tree.read(rel)
    heads = list(re.finditer(r'\bfn\s+' + re.escape(name) + r'\s*[(<]', text))
    if len(heads) != 1:
        raise Refused(f'cannot read fn {name} from {rel}{tree.where()}: it is defined {len(heads)} times')
    at = f'{rel}:{text.count(chr(10), 0, heads[0].start()) + 1}'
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
            tree.cited.append(f'{name} ({at})')
            return text[start:pos], at
    raise Refused(f'cannot read fn {name} from {at}{tree.where()}: its braces do not close')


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
    each name `release_gate.open_row_pins` reads from the queue stands in an
    entry of `MERGE_PINS`. The function and the tuple are the tree's own,
    compiled and evaluated from its source; the test's rule is checked to
    stand in its file."""
    src = tree.read(GATE_PY)
    test = tree.read(GATE_TEST)
    test_at = re.search(r'def ' + ROWS_GUARD + r'\(', test)
    if test_at is None or ROWS_RULE not in test:
        raise Refused(f'cannot read {ROWS_GUARD} from {GATE_TEST}{tree.where()}: the test or its rule '
                      f'`{ROWS_RULE}` is not there; the guard changed, and this reading with it')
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
        missing = [row for row in reading(text) if not any(row in pin for pin in pins)]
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
        return []
    known = export_names(path)
    if any(n.startswith(f'{ours.lower()}::') for n in known):
        return [f'the export holds a class named `{ours}` (OUR_TYPE, {ours_at}{tree.where()}): the exemption '
                f'is no longer safe ({EXPORT_GUARD}, {at})']
    return [f'item {n} names `{name}`, which the export does not hold ({path}; {EXPORT_GUARD}, {at}'
            f'{tree.where()}; docs/QUEUE.md:{i + 1}). Name the export\'s row, or ours as ours (`open()`, '
            f'`{ours}::…`)' for n, item, i in item_texts(text) for name in unknown_functions(item, known, ours)]


def refusals(text, tree):
    """What the paperwork guards would refuse in the queue `text`, against
    the bounds and pins `tree` holds: `[]` when nothing. Raises `Refused`
    when a bound or pin cannot be read."""
    return (item_refusals(text, tree) + byte_refusals(text, tree) + line_refusals(text, tree)
            + merge_pin_refusals(text, tree) + decision_refusals(tree) + capture_refusals(text, tree)
            + export_refusals(text, tree))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('old', type=int, nargs='?', help='the item that leaves')
    ap.add_argument('--with', dest='successors', type=Path, help='a file of the items that take its place')
    where = ap.add_mutually_exclusive_group()
    where.add_argument('--after', type=int, help='stand the successors after this item')
    where.add_argument('--before', type=int, help='stand the successors before this item')
    ap.add_argument('--line', nargs=2, action='append', default=[], metavar=('OLD', 'NEW'),
                    help='replace words that stand exactly once in the file')
    ap.add_argument('--queue', type=Path, help="the queue (default docs/QUEUE.md; under --rev, the commit's)")
    ap.add_argument('--tree', type=Path, default=ROOT, help='the tree whose Rust holds the bounds and pins')
    ap.add_argument('--dry-run', action='store_true')
    ap.add_argument('--check', action='store_true',
                    help='book nothing: hold the queue as it stands to the bounds and the pins')
    ap.add_argument('--rev', help='with --check: read the tree, and the queue unless --queue, at this commit')
    args = ap.parse_args(argv)
    if args.check == (args.old is not None):
        ap.error('name the item that leaves, or --check, and not both')
    if args.rev and not args.check:
        ap.error('--rev reads a commit, which is never booked into: it goes with --check')
    tree = Tree(args.tree, args.rev)
    try:
        if args.queue is None and args.rev:
            text = tree.read('docs/QUEUE.md')
        else:
            args.queue = args.queue or args.tree / 'docs' / 'QUEUE.md'
            text = args.queue.read_text()
        out = text if args.check else book(
            text, args.old, args.successors.read_text() if args.successors else '',
            args.after, args.before, args.line)
        problems = refusals(out, tree)
    except (Refused, OSError) as e:
        print(f'book.py refuses: {e}', file=sys.stderr)
        return 2
    for note in tree.notes:
        print(f'book.py: {note}', file=sys.stderr)
    if problems:
        for p in problems:
            print(f'book.py refuses: {p}', file=sys.stderr)
        print('the queue as it stands would be refused' if args.check else 'nothing written', file=sys.stderr)
        return 2
    if args.check:
        print(f'{len(numbers(text))} items; the bounds, the pins and the guards\' readings hold{tree.where()} '
              f'({", ".join(checked_lines(text, tree)) or "no scoreboard line"} read; the merge pins, the '
              f'decisions\' index, the captures and the export\'s names held'
              f'{" but the last" if tree.notes else ""})')
        return 0
    if not args.dry_run:
        args.queue.write_text(out)
    for n, a, _ in spans(out):
        print(out[a:out.find('\n', a)][:96])
    print(f'{len(numbers(text))} items before, {len(numbers(out))} after' + (' (dry run)' if args.dry_run else ''))
    return 0


if __name__ == '__main__':
    sys.exit(main())
