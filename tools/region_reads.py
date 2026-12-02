#!/usr/bin/env python3
"""Every read of the world's plain region in `crates/sim`, beside the original's (item 4974).

The original asks a cell's region two ways: `WorldData::get_tregion@006b52e0`, which answers
`region2` on a `0x100` cell whose tile is ocean, and the plain `WData.region` (through
`WorldData::get_region@006b5680` or inline). This crate spells the first `World::tregion_alt`
and the second `World::tregion` (a tile) or `World::region_of` (a cell). A port that reads the
plain region where its original asks `get_tregion` parts on a shore cell's water, and nothing
else tells the two apart (item 4967, `docs/CARAVAN.md` §7.1).

For each plain read outside tests this prints the enclosing function, the original functions
its comments cite (`Name@addr` or a bare `@addr`), and what each of those asks in the decompile
export: `tregion` (calls `get_tregion`, or inlines its `0x100` test), `region` (`get_region` or a
`.region` read), `region2`, or `-` (none of them; the read is the port's own, or sits in a
callee). The verdict column is `DIFFERS` when a cited original asks `get_tregion` and none reads
the plain region, `agrees` when one reads the plain region, `?` otherwise.

    python3 tools/region_reads.py                 # the table
    python3 tools/region_reads.py --differs       # only the rows that differ
    python3 tools/region_reads.py --markdown      # the table as the journal prints it
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / 'crates' / 'sim' / 'src'
EXPORT = Path.home() / 'ghidra-projects' / 'decomp'

# The plain reads: `world.tregion(` and `world.region_of(`, the receiver on the line or the
# line before (a chained call wraps).
PLAIN = re.compile(r'\.(tregion|region_of)\(')
CITE = re.compile(r'(?:([A-Za-z_][\w:]*)\s*)?@\s*([0-9a-f]{8})\b')
FN = re.compile(r'^(\s*)(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn\s+(\w+)')


BYNAME: dict[str, list[str]] = {}

# The hand reading, keyed `path:fn` (the path under `crates/sim/src`): the original's function and
# arm, and the verdict of the plain read still standing there. A function that asks both (`think_attack`, `think_scout`) is settled by the
# arm the port's read stands for, which no grep can tell; item 4974's journal has the table.
HAND = {
    'ai/army.rs:nearest_friendly_city': ('ObjectsData::find_city@0065ba90:26', 'agrees', 'the 0x200 arm reads WData.region inline'),
    'ai/army.rs:think_attack_city': ('Unit::think_attack@005f5a80:108', 'DIFFERS', "the unit's get_tregion; each city's plain at :209"),
    'ai/army.rs:find_probe_farm': ('ObjectsData::find_building@0065d260:35,65', 'agrees', 'plain inline, point and candidate'),
    'ai/army.rs:find_local_army': ('Armies::find_local_army@006f32e0', 'DIFFERS', 'get_tregion of the point'),
    'ai/army.rs:find_useful_army': ('Armies::find_useful_army@006f2fe0', 'DIFFERS', 'get_tregion of the point'),
    'groups/group/actions.rs:group_action_siege_attack_to': ('Group::action_siege_attack_to@0070d830:251', 'agrees', "the destination's plain; the anchor's get_tregion inlined at :236 (built, item 4974)"),
    'groups/group/query.rs:city_near': ('ObjectsData::find_city@0065ba90:26', 'agrees', 'the 0x200 arm reads WData.region inline'),
    'units/think/scout.rs:think_scout_with': ('Unit::think_scout@005f6010:113', 'DIFFERS', "the unit's get_tregion, read at :116, :203, :336, :354, :564"),
    'units/think/scout.rs:scout_cell': ('Unit::think_scout@005f6010:427', 'agrees', "the cell's plain; the unit's get_tregion at :113 (built, item 4974)"),
    'movement/roads.rs:step_road': ('PathFinder::find_road@00688a40:114', 'agrees', 'plain inline, both ends'),
    'orders/do_attack/live.rs:tregion': ('Unit::do_attack@005f1b80', 'DIFFERS', 'get_tregion, both sides; no plain read'),
    'cities/place.rs:in_enemy_territory': ('BuildTypeData::in_enemy_territory@00638b40:41', 'agrees', 'WData.region inline (+4)'),
    'units/think/fish.rs:think_fish': ('Unit::think_fish@005f4c60:74', 'agrees', "the cell's plain against the unit's get_tregion"),
    'orders/jobs.rs:find_construct_sites': ('Objects::find_builds@0065a120:42', 'agrees', 'plain inline at the searcher'),
}
NAMED = re.compile(r'`([A-Z]\w*::\w+)`')


def index() -> dict[str, tuple[str, str]]:
    out = {}
    path = EXPORT / 'INDEX.tsv'
    if not path.exists():
        sys.exit(f'region_reads.py: no decompile export at {path}')
    for line in path.read_text().splitlines():
        parts = line.split('\t')
        if len(parts) >= 3:
            out[parts[0].lower()] = (parts[1], parts[2])
            BYNAME.setdefault(parts[1], []).append(parts[0].lower())
    return out


def asks(body: str) -> set[str]:
    """What a decompiled body asks of a cell's region."""
    got = set()
    if 'get_tregion' in body:
        got.add('tregion')
    # get_tregion inlined: the cell's `0x100` test and the tile's `& 0x30) == 0x20` beside it
    # (`Group::action_siege_attack_to@0070d830:236`).
    if re.search(r'& 0x100\)', body) and re.search(r'& 0x30\)\s*==\s*0x20', body):
        got.add('tregion')
    # The plain read: `get_region`, a `.region` field, or inline off `World +0x134` (`wdata`, a
    # `WData` of 0x1c bytes, `region` at +4 and `region2` at +6).
    if (
        re.search(r'get_region\b', body)
        or re.search(r'(->|\.)region\b(?!2)', body)
        or re.search(r'field_0x134\s*\+\s*4\s*\+', body)
    ):
        got.add('region')
    if 'get_region2' in body or re.search(r'(->|\.)region2\b|field_0x134\s*\+\s*6\s*\+', body):
        got.add('region2')
    return got


def is_test_file(p: Path) -> bool:
    rel = p.relative_to(SRC).parts
    return p.name == 'tests.rs' or p.name.endswith('_tests.rs') or 'tests' in rel[:-1] or rel[0] == 'sweep'


def scan(idx):
    rows = []
    for p in sorted(SRC.rglob('*.rs')):
        if is_test_file(p):
            continue
        lines = p.read_text().splitlines()
        # Stop at the file's test module.
        end = len(lines)
        for i, ln in enumerate(lines):
            if ln.strip() == '#[cfg(test)]' and i + 1 < len(lines) and 'mod ' in lines[i + 1]:
                end = i
                break
        for i in range(end):
            ln = lines[i]
            code = ln.split('//')[0]
            m = PLAIN.search(code)
            if not m:
                continue
            recv = code[: m.start()] + (lines[i - 1] if i else '')
            if 'world' not in recv and 'world' not in code:
                continue  # a view's own trait method; its impl is scanned where it reads the world
            if re.search(r'fn (tregion|region_of)\b', code):
                continue
            # The enclosing fn: the nearest `fn` above at a lower indent than the site.
            ind = len(ln) - len(ln.lstrip())
            fn_line, fn_name = 0, '?'
            for j in range(i, -1, -1):
                f = FN.match(lines[j])
                if f and len(f.group(1)) < ind:
                    fn_line, fn_name = j, f.group(2)
                    break
            # Its doc comment and body up to the site.
            k = fn_line - 1
            while k >= 0 and (lines[k].strip().startswith(('///', '#[')) or not lines[k].strip()):
                if not lines[k].strip() and k < fn_line - 1 and not lines[k + 1].strip().startswith('///'):
                    break
                k -= 1
            text = '\n'.join(lines[k + 1 : i + 1])
            cites = []
            for name, addr in CITE.findall(text):
                if addr.lower() in idx and addr not in [a for _, a in cites]:
                    cites.append((idx[addr.lower()][0], addr))
            # A name cited without its address, when the export holds it once.
            for name in NAMED.findall(text):
                hits = BYNAME.get(name, [])
                if len(hits) == 1 and hits[0] not in [a for _, a in cites]:
                    cites.append((name, hits[0]))
            verdicts = []
            for name, addr in cites:
                body = (EXPORT / idx[addr.lower()][1]).read_text(errors='replace')
                verdicts.append((name, addr, asks(body)))
            any_t = any('tregion' in v for _, _, v in verdicts)
            any_r = any('region' in v for _, _, v in verdicts)
            verdict = 'DIFFERS' if any_t and not any_r else 'agrees' if any_r else '?'
            key = f'{p.relative_to(SRC)}:{fn_name}'
            if key in HAND:
                orig, verdict, why = HAND[key]
                verdicts = [(orig, '', {f'hand: {why}'})]
            rows.append(
                dict(
                    site=f'{p.relative_to(ROOT)}:{i + 1}',
                    kind=m.group(1),
                    fn=fn_name,
                    cites=verdicts,
                    verdict=verdict,
                )
            )
    return rows


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('--differs', action='store_true', help='only the rows that differ or are unknown')
    ap.add_argument('--markdown', action='store_true')
    a = ap.parse_args()
    rows = scan(index())
    if a.differs:
        rows = [r for r in rows if r['verdict'] != 'agrees']

    def cites(r):
        return '; '.join(
            f'`{n}{"@" + ad if ad else ""}` {",".join(sorted(v)) or "-"}' for n, ad, v in r['cites']
        ) or '(none cited)'

    if a.markdown:
        print('| site | ours | fn | the original asks | verdict |')
        print('|---|---|---|---|---|')
        for r in rows:
            print(f"| `{r['site'].removeprefix('crates/sim/src/')}` | `{r['kind']}` | `{r['fn']}` | {cites(r)} | {r['verdict']} |")
    else:
        for r in rows:
            print(f"{r['verdict']:8} {r['kind']:9} {r['site']:48} {r['fn']:32} {cites(r)}")
    n = {v: sum(r['verdict'] == v for r in rows) for v in ('DIFFERS', 'agrees', '?')}
    print(f"\n{len(rows)} plain reads: {n['DIFFERS']} differ, {n['agrees']} agree, {n['?']} unknown")


if __name__ == '__main__':
    main()
