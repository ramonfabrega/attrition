#!/usr/bin/env python3
"""sweep_standins.py — where an emulated sweep's own code stands in for the port.

    python3 tools/sweep_standins.py [FILE …]          every row, both classes
    python3 tools/sweep_standins.py --class b|c       one class
    python3 tools/sweep_standins.py --differ          class c whose name parts from the type record's
    python3 tools/sweep_standins.py --counts          the totals alone

A sweep of `crates/sim/src/sweep/` runs a function of the original under the
emulator and holds the port to its rows. What stands on the port's side of
that comparison is partly the sweep's own code, and a sweep holds the port
only where it is not. Twice on 2026-12-24 one stood green over a rule the
port did not hold (items 5628 and 5629): a closure that wrote a field itself,
and a view that read an offset under a name the port answered with another
field. This lists the places either can happen.

- **class b, a write**: the sweep writes a byte window (`m` the object, `c`
  the cells, `p` the places) that is then compared with the original's. The
  original's input memory is laid by `tools/emu/sweep_obj.py`, never in Rust,
  so every write to a window here is on our side. Adjoining writes are one
  *run*, and a run is what the guard's `// port:` comment annotates
  (`crates/sim/src/sweep_guard.rs`).
- **class c, a name**: an offset read under a name the port also answers: a
  method of an `impl … for` view, or a field of a port's struct
  (`width: rd(…, 0x18)`). Its last columns are the type record's name for the
  offset, and `differ` where the two names share no word.

The struct is the sweep's word: the object window `m` is the class in the
file's first line; any other window has one only where a comment
`// record: ArmyData` stands on the read, on the line above it, or above its
method. `?` is a window nothing names. The record comes from the decompile
export (`~/ghidra-projects/decomp/types.txt`, or `--types`), which is outside
the repository; without it the tool says so and leaves the column at `?`.

**What it does not see**: a read handed to the port by position (a call's
argument, a closure's return) has no name to set beside the record's; the
last line counts them. An answer a view *computes* is listed only by the
offsets it reads. The standalone sweeps under `crates/sim/tests/sweep/` are
not read unless named on the command line.

Tests: `tools/test_sweep_standins.py`.
"""
import argparse
import bisect
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SWEEP = ROOT / 'crates/sim/src/sweep'
TYPES = Path.home() / 'ghidra-projects/decomp/types.txt'

# Indexed names of a sweep that are no window: its logs, its call counters,
# its masks of a logged call. `sweep_guard.rs` holds the same list.
NOT_WINDOWS = {'log', 'lg', 'tok', 'turn', 'n', 'cur', 'held', 'heights', 'out'}

# A class's record, then the records its base classes add below it.
BASES = {
    'UnitData': 'ObjectData', 'BuildData': 'WallData', 'WallData': 'ObjectData',
    'AnimalData': 'UnitData', 'ObjectData': 'SubObjectData', 'SubObjectData': 'SubObject',
    'UnitTypeData': 'ObjectTypeData', 'BuildTypeData': 'ObjectTypeData', 'ObjectTypeData': 'TypeData',
}


def code_only(text):
    """`text` with comments and the insides of strings blanked, same length."""
    out = list(text)

    def blank(a, b):
        for k in range(a, b):
            if out[k] != '\n':
                out[k] = ' '
    i = 0
    while i < len(text):
        if text.startswith('//', i):
            j = text.find('\n', i)
            j = len(text) if j < 0 else j
            blank(i, j)
            i = j
        elif text.startswith('/*', i):
            j = text.find('*/', i)
            j = len(text) if j < 0 else j + 2
            blank(i, j)
            i = j
        elif text[i] == '"':
            j = i + 1
            while j < len(text) and text[j] != '"':
                j += 2 if text[j] == '\\' else 1
            blank(i + 1, min(j, len(text)))
            i = j + 1
        elif text[i] == "'":
            m = re.match(r"'(\\.[^']*|[^\\'])'", text[i:])
            if m:
                blank(i + 1, i + m.end() - 1)
                i += m.end()
            else:
                i += 1
        else:
            i += 1
    return ''.join(out)


def closing(code, at):
    """The index of the bracket that closes the one at `at`."""
    pair = {'(': ')', '[': ']', '{': '}'}
    want, depth = pair[code[at]], 0
    for i in range(at, len(code)):
        if code[i] == code[at]:
            depth += 1
        elif code[i] == want:
            depth -= 1
            if depth == 0:
                return i
    return len(code) - 1


def split_args(s):
    out, depth, start = [], 0, 0
    for i, ch in enumerate(s):
        if ch in '([{':
            depth += 1
        elif ch in ')]}':
            depth -= 1
        elif ch == ',' and depth == 0:
            out.append(s[start:i])
            start = i + 1
    out.append(s[start:])
    return [' '.join(a.split()) for a in out if a.strip()]


class Source:
    def __init__(self, name, text):
        self.name, self.text = name, text
        self.code = code_only(text)
        self.raw = text.split('\n')
        self.starts = [0] + [m.end() for m in re.finditer('\n', text)]

    def line(self, at):
        """The 1-based line of an index."""
        return bisect.bisect_right(self.starts, at)


INDEX = r'\[(?:[^\[\]]|\[(?:[^\[\]]|\[[^\[\]]*\])*\])*\]'
PLACE = r'(?<![\w.])[A-Za-z_][\w.]*(?:\((?:[^()]|\([^()]*\))*\))?(?:' + INDEX + ')+'
WR = re.compile(r'(?<!fn )(?<![\w.])(?:self\.)?(?:wr|w8|w16|w32|w64|wr\d+)\(')
COPY = re.compile(r'(' + PLACE[:-1] + r'*)\s*\.(copy_from_slice|fill)\(')
SET = re.compile(r'(' + PLACE + r')\s*(?:[-+|&^*]|<<|>>)?=(?![=>])')


def window(place):
    """Whether an indexed place is a byte window: its root is no known other
    thing, and no field of a port's struct is on its path."""
    root = re.match(r'[\w.]+', place).group(0)
    parts = root.split('.')
    if parts[0] == 'self':
        parts = parts[1:]
    elif parts[0] == 'w' and parts[1:2] in (['p'], ['c'], ['m']):
        parts = parts[1:]
    return len(parts) == 1 and parts[0] not in NOT_WINDOWS and not parts[0].isupper()


def last_index(place):
    """`x[a][b]` -> (`x[a]`, `b`)."""
    place = place.strip()
    if not place.endswith(']'):
        return place, '..'
    depth = 0
    for i in range(len(place) - 1, -1, -1):
        depth += {']': 1, '[': -1}.get(place[i], 0)
        if depth == 0:
            return place[:i], ' '.join(place[i + 1:-1].split())
    return place, '?'


def offset(expr):
    """An offset as the annotations spell it: a literal in hex, a range by
    its start, anything else as the sweep's own words without spaces."""
    expr = expr.split('..')[0] if '..' in expr else expr
    expr = re.sub(r'\s+as\s+\w+', '', expr).strip() or '0'
    lit = re.fullmatch(r'(0x[0-9a-fA-F_]+|[0-9][0-9_]*)(?:usize)?', expr)
    return f'+{int(lit.group(1).replace("_", ""), 0):#x}' if lit else '+' + re.sub(r'\s+', '', expr)


def writes(src):
    """`(start, end, target, offset)` of every write to a window, in order."""
    code, out = src.code, []
    helpers = [(m.start(), closing(code, code.find('{', m.start())))
               for m in re.finditer(r'\bfn (?:wr\d*|w\d+|unhex)\(|\blet wr\d+ = \|', code)]
    for m in WR.finditer(code):
        end = closing(code, m.end() - 1)
        args = split_args(code[m.end():end])
        if m.group(0).startswith('self.') and len(args) == 2:
            # A view's own writer, by address: `self.w32(node + 4, v)`.
            out.append((m.start(), end, 'an address', offset(args[0])))
        elif len(args) >= 3:
            out.append((m.start(), end, args[0].replace('&mut ', ''), offset(args[1])))
    for m in COPY.finditer(code):
        base, idx = last_index(m.group(1))
        if window(m.group(1)):
            out.append((m.start(), closing(code, m.end() - 1), base, offset(idx)))
    for m in SET.finditer(code):
        rest = code[m.end():].lstrip()
        if window(m.group(1)) and not rest.startswith(('"', 'format!', 'Some(')) \
                and not re.search(r'\blet (?:mut )?$', code[:m.start()]):
            base, idx = last_index(m.group(1))
            out.append((m.start(), code.find(';', m.end()), base, offset(idx)))
    return sorted(w for w in out if not any(a <= w[0] <= b for a, b in helpers))


def runs(src):
    """The writes, adjoining ones together: nothing but blanks, comments,
    `;`, `)` and `}` of a write's own statement between two."""
    out = []
    for w in writes(src):
        if out and re.fullmatch(r'[\s;)]*', src.code[out[-1][-1][1] + 1:w[0]]):
            out[-1].append(w)
        else:
            out.append([w])
    return out


NOTE = re.compile(r'port: ([\w:]+(?:, [\w:]+)*): ((?:\+\S+(?: |$))+)(?:-- (.*))?')


def annotation(src, run):
    """The `// port:` comment on the run's first line or in the comment block
    just above it: `(who, offsets, why)`, or None when none parses."""
    at = src.line(run[0][0]) - 1
    block = []
    k = at - 1
    while k >= 0 and src.raw[k].lstrip().startswith('//'):
        block.insert(0, src.raw[k].strip().lstrip('/').strip())
        k -= 1
    tail = re.search(r'// (port: .*)', src.raw[at])
    m = NOTE.search(tail.group(1) if tail else ' '.join(block))
    return (m.group(1), m.group(2).split(), m.group(3) or '') if m else None


READ = re.compile(r'\brd\d*\(|\bfrom_le_bytes\(|(?<![\w.])(?:self\.)?[mcp](?:\[[^\[\]]*\])+')


def reads(src, a, b):
    """`(index, window, offset)` of the reads in `code[a:b]`."""
    code, out, i = src.code, [], a
    while True:
        m = READ.search(code, i, b)
        if not m:
            return out
        if m.group(0).startswith('rd'):
            end = closing(code, m.end() - 1)
            args = split_args(code[m.end():end])
            if len(args) >= 2 and not code[:m.start()].endswith('fn '):
                out.append((m.start(), args[0].replace('&', ''), offset(args[1])))
            i = m.end()
        elif m.group(0).startswith('from'):
            i = m.end()
        else:
            place = m.group(0)
            base, idx = last_index(place)
            root = base.replace('self.', '')
            # `p[k]` alone is a window; `p[k][4]` and `m[4]` are bytes of one.
            if root == 'm' or '[' in root:
                out.append((m.start(), base, offset(idx)))
            i = m.end()


def record_of(src, at, head, win):
    """The struct the sweep says a window is."""
    for k in (at, at - 1, head, head - 1):
        if 0 < k <= len(src.raw):
            m = re.search(r'// record: (\w+)', src.raw[k - 1])
            if m:
                return m.group(1)
    if win in ('m', 'self.m'):
        m = re.search(r'`(\w+)::', src.raw[0])
        return m.group(1) if m else ''
    return ''


def names(src):
    """Class c: `(line, name, window, offset, struct)`, and the count of the
    reads that stand under no name."""
    code, out = src.code, []
    seen = {w[0] for w in writes(src)}
    for im in re.finditer(r'\bimpl(?:<[^>]*>)?\s+[\w:]+(?:<[^>]*>)?\s+for\s+\w+[^{]*', code):
        body_end = closing(code, im.end())
        for fm in re.finditer(r'\bfn (\w+)', code[im.end():body_end]):
            at = im.end() + fm.start()
            brace = code.find('{', at)
            for r, win, off in reads(src, brace, closing(code, brace)):
                if r not in seen:
                    seen.add(r)
                    out.append((src.line(r), fm.group(1), win, off,
                                record_of(src, src.line(r), src.line(at), win)))
    for fm in re.finditer(r'(?<![\w:.])([a-z_]\w*):(?!:)\s*(?=[^,;{}]*(?:\brd\d*\(|[mcp]\[))', code):
        end = fm.end()
        depth = 0
        while end < len(code) and not (depth == 0 and code[end] in ',;})'):
            depth += {'(': 1, '[': 1, '{': 1, ')': -1, ']': -1, '}': -1}.get(code[end], 0)
            end += 1
        for r, win, off in reads(src, fm.end(), end):
            if r not in seen:
                seen.add(r)
                out.append((src.line(r), fm.group(1), win, off,
                            record_of(src, src.line(r), src.line(fm.start()), win)))
    helpers = [(m.start(), closing(code, code.find('{', m.start())))
               for m in re.finditer(r'\bfn (?:rd\d*|r\d+|wr\d*|w\d+|unhex)\(', code)]
    rest = [r for r, _, _ in reads(src, 0, len(code)) if r not in seen
            and not any(a <= r <= b for a, b in helpers)]
    return sorted(out), len(rest)


class Types:
    """`types.txt`'s records: a field's name by its offset."""

    def __init__(self, text):
        self.structs, here = {}, None
        for line in text.split('\n'):
            m = re.match(r'(?:struct|union|class) /rise\.pdb/(\S+)  // size (0x[0-9a-f]+)', line)
            if m:
                here = self.structs.setdefault(m.group(1), [])
                continue
            m = re.match(r'\s+\+(0x[0-9a-f]+)\s+(.*?)\s{2,}(\S*)\s*$', line)
            if m and here is not None:
                here.append((int(m.group(1), 16), m.group(2).strip(), m.group(3)))
            elif not line.strip():
                here = None

    def name(self, struct, off):
        """The field that holds byte `off` of `struct` or of a base under it:
        `list+0x4` inside one, '' when no record says."""
        for s in ([struct] if struct.endswith('Data') else [struct + 'Data', struct]):
            while s:
                fields = self.structs.get(s) or []
                if fields and off >= fields[0][0]:
                    at, ty, name = [f for f in fields if f[0] <= off][-1]
                    name = name or ty
                    return name if at == off else f'{name}+{off - at:#x}'
                s = BASES.get(s)
        return ''


def words(name):
    out = set()
    for w in re.split(r'[_\W\d]+', re.sub(r'\+0x[0-9a-f]+', '', name)):
        out |= {p.lower() for p in re.findall(r'[A-Z]?[a-z]+|[A-Z]+', w)}
    return out - {'set', 'is', 'has', 'get', 'the', 'of', 'data', 'num', 'my'}


def alike(sweep, record):
    """Whether two names share a word, or a word of one begins one of the other's."""
    return any(a.startswith(b) or b.startswith(a) for a in words(sweep) for b in words(record))


def main(argv=None, out=None):
    out = out or sys.stdout
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('files', nargs='*')
    ap.add_argument('--class', dest='cls', choices='bc')
    ap.add_argument('--differ', action='store_true')
    ap.add_argument('--counts', action='store_true')
    ap.add_argument('--types', type=Path, default=TYPES)
    args = ap.parse_args(argv)
    files = [Path(f) for f in args.files] or sorted(SWEEP.glob('*.rs'))
    types = None
    if args.types.is_file():
        types = Types(args.types.read_text(errors='replace'))
    else:
        print(f'no type records at {args.types}: the record column is `?`', file=out)
    total = dict.fromkeys(('writes', 'runs', 'annotated', 'names', 'named', 'differ', 'unnamed'), 0)
    cls = 'c' if args.differ else args.cls
    for path in files:
        if path.name == 'support.rs':
            continue
        src = Source(path.name, path.read_text())
        for run in runs(src):
            note = annotation(src, run)
            total['runs'] += 1
            total['writes'] += len(run)
            total['annotated'] += bool(note)
            if args.counts or cls == 'c':
                continue
            said = f'port: {note[0]}' if note else 'no `// port:` comment'
            for a, _, target, off in run:
                print(f'{src.name}:{src.line(a)}  b  {off}  {target}  {said}', file=out)
        found, unnamed = names(src)
        total['unnamed'] += unnamed
        for line, name, win, off, struct in found:
            field = ''
            if types and struct and re.fullmatch(r'\+0x[0-9a-f]+', off):
                field = types.name(struct, int(off[1:], 16))
            differ = bool(field) and not alike(name, field)
            total['names'] += 1
            total['named'] += bool(field)
            total['differ'] += differ
            if args.counts or cls == 'b' or (args.differ and not differ):
                continue
            print(f'{src.name}:{line}  c  {off}  {name}  {win}  {struct or "?"}.{field or "?"}'
                  f'{"  differ" if differ else ""}', file=out)
    print(f'class b: {total["writes"]} writes in {total["runs"]} runs, {total["annotated"]} runs annotated; '
          f'class c: {total["names"]} names, {total["named"]} with a type record, {total["differ"]} differ; '
          f'{total["unnamed"]} reads under no name', file=out)
    return 0


if __name__ == '__main__':
    sys.exit(main())
