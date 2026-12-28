#!/usr/bin/env python3
"""The tests of `crates/sim` and `crates/client` that read a kept table past
the fixture door (item 5597): `python3 tools/table_doors.py [--count] [crate ...]`.

An oracle test holds ours to a table the original wrote, kept under
`~/ron-data` and never in git. Where it finds the table by a variable no gate
sets, or by a path it opens itself, it prints "skipping" and passes with the
table gone, and no gate says so. `rondata`'s door (`testenv::experiment`)
writes each request to the fixture audit, so `--require-fixtures` is red on a
missing one. This lists every test that reaches a table without the door: the
test, the variables, the path, and whether the path stands.

A **reader** is a function whose code names a `RON_` variable outside
`NOT_TABLES`, or a path under `ron-data`. A test is listed when it is a reader
or calls one, by name, through functions of its own file or `<module>::<name>`
of another. A reader that calls a door (`DOORS`), or that is red on a missing
table under the gate's audit, is not counted. The reading
is of the text: a table reached through a method or a trait is missed.
"""
import argparse
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent.parent
HOME = Path.home()
CRATES = ('sim', 'client')
DOORS = re.compile(r"\b(?:testenv::experiment|experiment|kept_table)\(|RON_FIXTURE_AUDIT_DIR")
# Variables that name no table of the original's: where the game, its logs, its
# saves and its recordings are, a print's switch, a file a test writes, and
# `RON_EMU_TABLE`, whose test runs the emulator itself where it is not set.
NOT_TABLES = re.compile(
    r'RON_(?:INSTALL|GAMELOG_DIR|SAVES_DIR|RECGAME_DIR|PREFS|FIXTURE_AUDIT_DIR|LOG_SUMS|DEBUG_\w+|PROBE_\w+|'
    r'\w*STILL_DIR|\w*STILLS|RES_APART|\w*_CASES|RELEASE_PRINT|CARD_FRAME|RING_DUMP|PLATES_ONCE|CLOCK_\w+|'
    r'SWEEP\w*|EMU_\w+|STACKS|UV|WHOLE_FRAMES)$')
FN = re.compile(r'^(\s*)(?:pub(?:\([^)]*\))? )?(?:const )?fn (\w+)')
STRING = re.compile(r'"((?:[^"\\]|\\.)*)"')
DOC_PATH = re.compile(r'~/(ron-data/[^`)\s,;:]+)')


class Function:
    def __init__(self, file, line, name, is_test, doc, code):
        self.file, self.line, self.name, self.is_test = file, line, name, is_test
        text = '\n'.join(code)
        self.calls = set(re.findall(r'(?:(\w+)::)?(\w+)(?=\()', text))
        # A function handed on by name: `Option::or_else(packet)`.
        self.calls |= {('', n) for n in re.findall(r'[(,]\s*(\w+)\s*[),]', text)}
        strings = [re.sub(r'\\\n\s*', '', s) for s in STRING.findall(text)]
        self.variables = sorted({s for s in strings if re.fullmatch(r'RON_[A-Z0-9_]+', s) and not NOT_TABLES.match(s)})
        logs = 'ron-data/AppData'
        self.literals = [s for s in strings if logs not in s]
        kept = any('ron-data' in s for s in self.literals)
        self.door = bool(DOORS.search(text))
        self.reads = bool(self.variables or kept) and not self.door
        joined = re.sub(r'\s*\n\s*///? ?', ' ', '\n'.join(doc))
        self.doc_paths = DOC_PATH.findall(re.sub(r'(?<=/) (?=\w)', '', joined))


def functions(path, text):
    lines, out, i = text.split('\n'), [], 0
    while i < len(lines):
        m = FN.match(lines[i])
        if not m:
            i += 1
            continue
        end = i
        while end < len(lines) and lines[end] != m[1] + '}' and not (end == i and lines[i].endswith('}')):
            end += 1
            if end < len(lines) and end > i and FN.match(lines[end]) and FN.match(lines[end])[1] == m[1]:
                break  # a trait's signature, with no body
        head = i
        while head and lines[head - 1].startswith((m[1] + '//', m[1] + '#')):
            head -= 1
        above = lines[head:i]
        code = [line for line in lines[i:end + 1] if not line.lstrip().startswith('//')]
        out.append(Function(path, i + 1, m[2], any(l.strip() == '#[test]' for l in above),
                            [l for l in above if '//' in l], code))
        i = end + 1
    return out


def module(path):
    """The name a path calls this file's functions by."""
    parts = Path(path).with_suffix('').parts
    return parts[-2] if parts[-1] in ('tests', 'mod') and len(parts) > 1 else parts[-1]


def listed(sources):
    """`(test, its readers)` for each test that reaches a table past the door;
    `sources` is `{path: text}` of one crate."""
    every = [f for path, text in sources.items() for f in functions(path, text)]
    here, by_module = {}, {}
    for f in every:
        here.setdefault((f.file, f.name), []).append(f)
        by_module.setdefault((module(f.file), f.name), []).append(f)
        if Path(f.file).stem == 'tests':
            by_module.setdefault(('tests', f.name), []).append(f)
    out = []
    for test in (f for f in every if f.is_test):
        seen, stack, readers = {id(test)}, [test], []
        while stack:
            f = stack.pop()
            if f.reads:
                readers.append(f)
            for mod, name in f.calls:
                if mod in ('', 'super', 'Self', 'self'):
                    found = here.get((f.file, name), ())
                else:
                    found = by_module.get((mod, name), ())
                for g in found:
                    if id(g) not in seen and not g.is_test:
                        seen.add(id(g))
                        stack.append(g)
        if readers:
            out.append((test, readers))
    return out


def tables(test, readers):
    """The paths the test names, under home: the literals of its readers and
    its own, whole or under the experiments' directory, else its document's."""
    names = []
    for f in [test, *readers]:
        for s in f.literals:
            if '/' in s and not re.search(r'[{<*\s]', s):
                names.append(s)
    names += test.doc_paths + [p for f in readers for p in f.doc_paths]
    out = []
    for name in (n for n in names if not re.search(r'[<*]', n)):
        name = name.lstrip('~/').rstrip('/.')
        options = [HOME / name, HOME / 'ron-data' / name, HOME / 'ron-data/lab-experiments' / name]
        path = next((p for p in options if p.exists()), None)
        if path is None:
            if '-item-' not in name and 'ron-data/' not in name:
                continue
            path = options[0] if name.startswith('ron-data') else options[2]
        if path not in out and path.name not in ('ron-data', 'lab-experiments'):
            out.append(path)
    return out


def sources(crate, root=ROOT):
    base = root / 'crates' / crate
    return {str(p.relative_to(root)): p.read_text(errors='replace') for p in sorted(base.rglob('*.rs'))}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('crates', nargs='*', default=CRATES)
    parser.add_argument('--count', action='store_true', help='the last lines alone')
    args = parser.parse_args(argv)
    for crate in args.crates or CRATES:
        rows, missing = listed(sources(crate)), {}
        for test, readers in rows:
            paths = tables(test, readers)
            state = 'no path named' if not paths else 'on disk' if all(p.exists() for p in paths) else 'MISSING'
            missing[state] = missing.get(state, 0) + 1
            if args.count:
                continue
            variables = ','.join(sorted({v for f in readers for v in f.variables})) or '-'
            shown = ' '.join(('' if p.exists() else '!') + str(p).replace(str(HOME), '~') for p in paths) or '-'
            print(f'{state}\t{test.file}:{test.line}\t{test.name}\t{variables}\t{shown}')
        print(f'{crate}: {len(rows)} tests read a kept table past the fixture door; '
              f'''{missing.get('MISSING', 0)} of them name one that is not on disk, {missing.get('no path named', 0)} name none this reads''')
    return 0


if __name__ == '__main__':
    sys.exit(main())
