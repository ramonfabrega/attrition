"""The reflex runs every test that holds the queue's lines to a pin.

The pass of 2026-12-06, second: a booking's title missed the form
`a_battery_past_its_trigger_has_its_successor_in_the_queue` asks, and the
booking gate went red on it at its eighth step, 44 minutes in. The gate's
guard step, minutes in, runs `tools/guard.sh`, whose `rondata` filter was
`the_handoff` alone; the test is not named so. A test that reads
`docs/QUEUE.md` is one a booking can turn red with a line, so each is
matched by a filter of the reflex's, or stands in `LEFT` with what it
needs that the reflex has not.
"""
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / 'crates/rondata/src'
GUARD = ROOT / 'tools/guard.sh'

# Tests that read the queue and are left to the release step, each with why.
LEFT = {
    'every_whole_scoreboard_word_is_audited': 'walks the corpus for each word; a lane gate names it as a filter',
    'the_closed_form_owes_the_same_audits': 'the same walk',
}


def bodies(text):
    """`(start, name, body)` for each `fn` of `text`, a body running to the
    next `fn`: braces in a format string or a char make a matched count
    wrong, and what follows a function before the next one is its own
    attributes and comments."""
    marks = [(m.start(), m.group(1)) for m in re.finditer(r'\bfn (\w+)\s*(?:<[^>]*>)?\(', text)]
    return [(at, name, text[at:(marks[k + 1][0] if k + 1 < len(marks) else len(text))])
            for k, (at, name) in enumerate(marks)]


def code(text):
    """`text` with its line comments out: a test that names the file in a
    comment does not read it."""
    return '\n'.join(l for l in text.splitlines() if not l.lstrip().startswith('//'))


def queue_readers(src=SRC):
    """`{test name: file}` for every `#[test]` under `src` whose body
    reads `docs/QUEUE.md`, itself or through a function of its file that
    does."""
    found = {}
    for path in sorted(src.rglob('*.rs')):
        text = code(path.read_text())
        if 'docs/QUEUE.md' not in text:
            continue
        fns = bodies(text)
        direct = {name for _, name, b in fns if 'docs/QUEUE.md"' in b}
        for at, name, b in fns:
            if '#[test]' not in text[max(0, at - 160):at]:
                continue
            if name in direct or any(re.search(rf'\b{h}\(', b) for h in direct if h != name):
                found[name] = str(path.relative_to(src))
    return found


def reflex_filters(script=None):
    """The filters `tools/guard.sh` hands `cargo test -p rondata` when it is
    the driver's (no `RON_LANE`), module filters included."""
    text = (script if script is not None else GUARD.read_text())
    out = []
    for line in text.splitlines():
        m = re.search(r'cargo test -q "\$\{PROFILE\[@\]\}" -p rondata (?:--lib )?(?:-- )?(.*?)(?:; fi)?$', line)
        if m:
            out += m.group(1).split()
    return out


def covered(name, file, filters):
    module = file.removesuffix('.rs').replace('/', '::') + '::'
    return any(f in name or (f.endswith('::') and module.startswith(f)) or name in f for f in filters)


class TheReflex(unittest.TestCase):
    def test_the_scan_finds_the_tests_and_the_filters(self):
        readers = queue_readers()
        self.assertIn('the_handoff_s_parity_line_is_the_pinned_sample', readers)
        self.assertIn('a_battery_past_its_trigger_has_its_successor_in_the_queue', readers)
        self.assertIn('the_handoff', reflex_filters())

    def test_every_test_that_reads_the_queue_is_in_the_reflex_or_left_by_name(self):
        filters = reflex_filters()
        readers = queue_readers()
        missed = sorted(n for n, f in readers.items() if n not in LEFT and not covered(n, f, filters))
        self.assertEqual(missed, [], 'tools/guard.sh runs none of these, and each reads docs/QUEUE.md: '
                         'add a filter to its `-p rondata` line, or the test to LEFT with what it needs')
        stale = sorted(n for n in LEFT if n not in readers)
        self.assertEqual(stale, [], 'LEFT names a test that no longer reads the queue')

    def test_a_filter_dropped_from_the_script_is_named(self):
        script = GUARD.read_text().replace(' successor', '')
        readers = queue_readers()
        missed = [n for n, f in readers.items() if n not in LEFT and not covered(n, f, reflex_filters(script))]
        self.assertIn('a_battery_past_its_trigger_has_its_successor_in_the_queue', missed)


if __name__ == '__main__':
    unittest.main()
