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

Every bound and pin is read from the Rust that defines it, by `Tree.const`,
never copied here; one that cannot be read refuses the booking rather than
falling back to a number. `--check` holds the queue as it stands to the same
without booking (`--rev <commit>` reads the queue and the tree at a commit:
`python3 tools/book.py --check --rev ec15b46e0^` replays the first slip).
What it does not hold: `QUEUE_SECTIONS`' line pins, the handoff's length,
the batteries' and the floors' lines, and a section the queue lacks; the
guards still read those.

It does not commit, mint a number, or know the seats' order: the guard
(`the_handoff_s_unseated_rows_stand_in_the_seats_order`) and
`queueledger.py` still read the file, and `tools/guard.sh the_handoff_s`
is the reflex after it.
"""
import argparse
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


def refusals(text, tree):
    """What the paperwork guards would refuse in the queue `text`, against
    the bounds and pins `tree` holds: `[]` when nothing. Raises `Refused`
    when a bound or pin cannot be read."""
    return item_refusals(text, tree) + byte_refusals(text, tree) + line_refusals(text, tree)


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
    if problems:
        for p in problems:
            print(f'book.py refuses: {p}', file=sys.stderr)
        print('the queue as it stands would be refused' if args.check else 'nothing written', file=sys.stderr)
        return 2
    if args.check:
        print(f'{len(numbers(text))} items; the bounds and the pins hold{tree.where()} '
              f'({", ".join(checked_lines(text, tree)) or "no scoreboard line"} read)')
        return 0
    if not args.dry_run:
        args.queue.write_text(out)
    for n, a, _ in spans(out):
        print(out[a:out.find('\n', a)][:96])
    print(f'{len(numbers(text))} items before, {len(numbers(out))} after' + (' (dry run)' if args.dry_run else ''))
    return 0


if __name__ == '__main__':
    sys.exit(main())
