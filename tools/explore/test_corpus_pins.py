"""Every test that lists the shared corpus is one a lane gate runs, or is left by name.

The drain of 2026-12-06, third (DECISIONS 178 §2): item 5099 filed two start
dumps into the archive every worktree shares. Its lane gates ran its
filters and were green; its booking gate went red twice, on
`diff::transfer`'s pair counts and on sixteen batteries' rule tests, each a
test that lists the corpus and that the lane's filters did not name.

A test lists the corpus when it calls one of two doors, `corpus::listed`
or `lobby::lobbies_on_disk`, itself or through a function of its file: what
it then pins moves with any capture a branch heads. Each such test is kept
by every lane gate (`release_gate.LANE_KEPT`, the `CORPUS_PINS` among
them) or stands in `LEFT` with why a lane may leave it. The batteries' rule
is no such test since this pass: `lobby::rule_lobbies` reads
`lobby::rule::NAMES`, and the last case holds it off both doors.

The scan's limit: a helper is followed inside its own file. A test that
reaches a door through another file's helper is not found.
"""
import importlib.util
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CRATES = ROOT / 'crates'
DOORS = (r'corpus::listed\(', r'\blobbies_on_disk\(')

spec = importlib.util.spec_from_file_location('release_gate', ROOT / 'tools/release_gate.py')
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)

# A test that lists the corpus and a lane gate may leave: `(crate, a
# substring of its path, why)`. The path is `<module>::<test>`, the module
# read off the file.
LEFT = (
    ('rondata', 'mapgen::', "reads its own map's start dumps and pins no count over the listing; "
                            "a start item's brief names `mapgen::`"),
    ('rondata', 'lobby::the_page_starts_every_lobby_on_disk',
     '92 s; `LOBBY_STARTS`, which the kept `the_page_sets_every_lobby_on_disk` names in its red'),
    ('rondata', 'lobby::a_bent_page_parts_the_east_indies_start', 'finds one lobby by its capture; pins no count'),
    ('rondata', 'lobby::a_dump_filed_later_moves_no_row_of_a_rule', 'lists a scratch directory it writes itself'),
    ('rondata', 'diff::start::every_lobby_s_start_built_from_its_choices',
     '55 s; `START_BUILT`, which the kept lobby count names in its red'),
    ('rondata', 'rules_section::the_window_header_from_the_install_equals_the_donor_s',
     'counts the lobbies a finished recording serves, 12 of 12; a start dump with no recording moves neither'),
    ('client', '', "the client crate's targets are the booking gate's unless the lane touches the crate "
                   '(DECISIONS 132 §6); the kept lobby count names `CAPITAL_IN_FRAME` in its red'),
)


def bodies(text):
    """`(start, name, body)` for each `fn` of `text`, a body running to the
    next `fn` (`test_guard_reflex.bodies`)."""
    marks = [(m.start(), m.group(1)) for m in re.finditer(r'\bfn (\w+)\s*(?:<[^>]*>)?\(', text)]
    return [(at, name, text[at:(marks[k + 1][0] if k + 1 < len(marks) else len(text))])
            for k, (at, name) in enumerate(marks)]


def code(text):
    return '\n'.join(l for l in text.splitlines() if not l.lstrip().startswith('//'))


def reaches(text):
    """The functions of `text` that call a door, themselves or through
    another function of the file, called or handed on by name
    (`CORPUS.get_or_init(read_corpus)`, `diff::transfer`'s)."""
    fns = bodies(code(text))
    inner = {name: body[body.index('('):] for _, name, body in fns}
    reach = {name for name, body in inner.items() if any(re.search(d, body) for d in DOORS)}
    grew = True
    while grew:
        grew = False
        for name, body in inner.items():
            if name not in reach and any(re.search(rf'\b{h}\(|[(,]\s*{h}\s*[),]', body) for h in reach):
                reach.add(name)
                grew = True
    return reach


def corpus_readers(crates=CRATES):
    """`{(crate, path)}` for every `#[test]` under `crates/*/src` that
    lists the corpus, `path` its `<module>::<test>`."""
    found = set()
    for src in sorted(crates.glob('*/src')):
        for file in sorted(src.rglob('*.rs')):
            text = code(file.read_text())
            if not any(re.search(d, text) for d in DOORS):
                continue
            reach = reaches(text)
            module = str(file.relative_to(src)).removesuffix('.rs').replace('/', '::')
            for at, name, _ in bodies(text):
                if name in reach and '#[test]' in text[max(0, at - 200):at]:
                    found.add((src.parent.name, f'{module}::{name}'))
    return found


def kept(path, pins):
    """Whether a lane gate keeps the test at `path`: a pin names its
    module, its name, or both with a `tests::` between them."""
    module, _, name = path.rpartition('::')
    return any(p in f'{module}::{name}' or p in f'{module}::tests::{name}' for p in pins)


def left(crate, path):
    return [why for c, part, why in LEFT if c == crate and part in path]


def missed(readers, pins):
    return sorted(f'{crate} {path}' for crate, path in readers
                  if not (crate == 'rondata' and kept(path, pins)) and not left(crate, path))


class TheCorpusPins(unittest.TestCase):
    def test_the_scan_finds_the_tests_that_list_the_corpus(self):
        readers = corpus_readers()
        for known in (('rondata', 'diff::transfer::the_held_leaves_transfer_on_the_original_s_printed_inputs'),
                      ('rondata', 'lobby::the_page_sets_every_lobby_on_disk'),
                      ('rondata', 'diff::checksum_lines::packets::every_packet_is_wired_to_its_game_or_named'),
                      ('client', 'opening::the_capital_in_the_opening_frame')):
            self.assertIn(known, readers)

    def test_every_test_that_lists_the_corpus_is_kept_by_a_lane_gate_or_left_by_name(self):
        readers = corpus_readers()
        self.assertEqual(missed(readers, gate.LANE_KEPT), [],
                         'each lists the shared corpus (`corpus::listed`, `lobbies_on_disk`), so a capture '
                         'another item heads can move what it pins, and no lane gate runs it: name it in '
                         '`release_gate.CORPUS_PINS` if it is seconds, or in LEFT with why a lane may leave it')
        stale = [f'{c} {part}' for c, part, _ in LEFT
                 if not any(crate == c and part in path for crate, path in readers)]
        self.assertEqual(stale, [], 'LEFT names a test that no longer lists the corpus')

    def test_a_pin_dropped_from_the_lane_s_set_is_named(self):
        without = tuple(k for k in gate.LANE_KEPT if k != 'diff::transfer::')
        self.assertIn('rondata diff::transfer::the_held_leaves_transfer_on_the_original_s_printed_inputs',
                      missed(corpus_readers(), without))

    def test_the_batteries_rule_reads_its_names_and_lists_nothing(self):
        text = (CRATES / 'rondata/src/lobby.rs').read_text()
        reach = reaches(text)
        self.assertIn('lobbies_on_disk', reach)
        self.assertNotIn('rule_lobbies', reach)
        self.assertNotIn('rule_lobbies_of', reach)
        bent = text.replace('rule_lobbies_of(dir, &rule::NAMES)',
                            'lobbies_on_disk(dir, crate::corpus::Ledger::of_tree())')
        self.assertNotEqual(bent, text)
        self.assertIn('rule_lobbies', reaches(bent))


if __name__ == '__main__':
    unittest.main()
