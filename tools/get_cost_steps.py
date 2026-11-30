#!/usr/bin/env python3
"""get_cost_steps.py — `TypeData::get_cost@00664090`, listed whole, against ours.

    python3 tools/get_cost_steps.py [--install <game dir>] [--export <decomp dir>] [--count] [--open]

Item 4865 (`docs/COSTS.md`, "The discounts", the paragraph after the Tech Cost bands). Three items built one term each of
this function for rows 133 and 93, each after its own first act read the same
listing; the readings' ledger held two more, and nothing said how much of the
function was left. This lists it.

A **step** is a tuning row the function reads: each `constantsc->NAME` in the
decompile export, in the listing's order, the reads of one constant within a
dozen lines of each other one step (Despotism's three tiers are three, the
Greek classical arm's three reads of one constant one); and the lobby's
`tech_cost` byte, the one step that reads no constant. A step's status:

- **carried** — the simulation's own source (`crates/sim/src`, outside
  `core/tuning.rs` and outside test code) reads the row by its name
  (`.name`), or reads the array a numbered row loads into (`.name[`, for
  `NAME2`, `NAME3`); for `tech_cost`, `lobby.tech_cost`.
- **cut** — the step's predicate holds only in Conquer the World or a
  scenario (CLAUDE.md, "Cut from v1"), named with why.
- **zero** — not carried, and the install's `rules.xml` ships the row as 0:
  the step is the identity in every lobby the install can start.
- **open** — none of these: a step ours does not take and the install can
  reach.

Not a fidelity claim. A row read is not proof that the step sits where the
original's does or reads the same predicate — the items that built each
one hold that, with a diff or a packet. The steps that read no tuning row
(the American government's zero, the scenario's free techs and units, the
spell arms) are not listed. Exit 0; 2 when the export is not on this
machine.
"""
import argparse
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXPORT = Path.home() / 'ghidra-projects/decomp'
FUNC = 'funcs/TypeData/get_cost@00664090.c'

CUT = {
    'ctw_age_cost': 'Conquer the World: the game\'s semaphore bit 17 (`Game +0x822 & 2`, docs/LEADERS.md)',
    'ctw_great_thinker_discount': 'Conquer the World: a Great Thinker card',
    'charles_unit_cost': 'a scenario hero: `num_units` is by unit ordinal, and 319 is Archduke Charles, '
                         'whose `TRIBE_MASK` is empty',
}

READ = re.compile(r'constantsc->([a-z_0-9]+)')
TECH_COST = re.compile(r'\._s_0\.tech_cost\b')
TEST_MOD = re.compile(r'^#\[cfg\(test\)\]\s*$')


def steps(text):
    """`[(line, name)]` in the listing's order, one per step."""
    out, last = [], {}
    for n, line in enumerate(text.splitlines(), 1):
        for name in READ.findall(line):
            if name in last and n - last[name] <= 12:
                last[name] = n
                continue
            last[name] = n
            out.append((n, name))
        if TECH_COST.search(line):
            out.append((n, 'tech_cost'))
    return out


def sim_source(root=ROOT):
    """The simulation's own source, test code cut: a file named for tests,
    a `tests/` directory, and everything after a file's first `#[cfg(test)]`
    line that a `mod` follows."""
    parts = []
    for path in sorted((root / 'crates/sim/src').rglob('*.rs')):
        rel = path.relative_to(root / 'crates/sim/src').as_posix()
        if rel == 'core/tuning.rs' or path.name == 'tests.rs' or path.name.endswith('_tests.rs') \
                or '/tests/' in f'/{rel}' or rel.startswith('sweep/'):
            continue
        lines = path.read_text().splitlines()
        for i, line in enumerate(lines):
            if TEST_MOD.match(line) and i + 1 < len(lines) and lines[i + 1].lstrip().startswith('mod '):
                lines = lines[:i]
                break
        parts.append('\n'.join(lines))
    return '\n'.join(parts)


def carried(name, source):
    if name == 'tech_cost':
        return re.search(r'lobby\.tech_cost\b', source) is not None
    if re.search(r'\.' + re.escape(name) + r'\b', source):
        return True
    base = re.sub(r'\d+$', '', name)
    return base != name and re.search(r'\.' + re.escape(base) + r'\[', source) is not None


def shipped(install):
    """`{lower name: first integer}` from the install's `rules.xml`, empty without one."""
    if install is None:
        return {}
    path = Path(install) / 'Data/rules.xml'
    if not path.exists():
        return {}
    out = {}
    for name, value in re.findall(r'<([A-Z_0-9]+) value="([^"]*)"', path.read_text(errors='replace')):
        m = re.search(r'-?\d+', value)
        if m:
            out.setdefault(name.lower(), int(m.group()))
    return out


def classify(listed, source, values):
    rows = []
    for line, name in listed:
        if carried(name, source):
            status, why = 'carried', ''
        elif name in CUT:
            status, why = 'cut', CUT[name]
        elif values.get(name) == 0:
            status, why = 'zero', 'ships 0'
        else:
            status, why = 'open', f'ships {values[name]}' if name in values else 'not in rules.xml'
        rows.append((line, name, status, why))
    return rows


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--install', default=os.environ.get('RON_INSTALL', str(ROOT.parent.parent.parent / 'game')))
    ap.add_argument('--export', default=str(EXPORT))
    ap.add_argument('--count', action='store_true', help='the counts line alone')
    ap.add_argument('--open', action='store_true', help='the open steps alone')
    a = ap.parse_args(argv)
    func = Path(a.export) / FUNC
    if not func.exists():
        print(f'get_cost_steps: no export at {func}', file=sys.stderr)
        return 2
    install = a.install if (Path(a.install) / 'Data/rules.xml').exists() else None
    if install is None:
        alt = ROOT / 'game'
        install = str(alt) if (alt / 'Data/rules.xml').exists() else None
    rows = classify(steps(func.read_text()), sim_source(), shipped(install))
    tally = {s: sum(1 for r in rows if r[2] == s) for s in ('carried', 'zero', 'cut', 'open')}
    if not a.count:
        for line, name, status, why in rows:
            if a.open and status != 'open':
                continue
            print(f'get_cost:{line:<5} {status:8} {name}{"  — " + why if why else ""}')
    print(f'steps {len(rows)}: carried {tally["carried"]}, zero {tally["zero"]}, cut {tally["cut"]}, '
          f'open {tally["open"]}' + ('' if install else '  (no install: zero is not told from open)'))
    return 0


if __name__ == '__main__':
    sys.exit(main())
