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
# The crates whose tests read the queue, each with a line of the reflex's.
CRATES = ('rondata', 'client')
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


def reflex_filters(script=None, crate='rondata'):
    """The filters `tools/guard.sh` hands `cargo test -p <crate>` when it is
    the driver's (no `RON_LANE`), module filters included."""
    text = (script if script is not None else GUARD.read_text())
    out = []
    for line in text.splitlines():
        m = re.search(rf'cargo test -q "\$\{{PROFILE\[@\]\}}" -p {crate} (?:--lib |--bins )?(?:-- )?(.*?)(?:; fi)?$', line)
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

    def test_the_client_s_queue_reader_is_in_the_reflex(self):
        # The pass of 2026-12-17: the play list's pin reads the queue's
        # `Play:` line from the client's crate, which the scan above never
        # opened and the script never built; a booking gate found it at
        # its release step, 34 minutes in. Item 5463 split the line's half
        # out as `the_handoff_s_play_line_is_the_pin`, the driver's.
        readers = queue_readers(ROOT / 'crates/client/src')
        self.assertIn('the_handoff_s_play_line_is_the_pin', readers)
        filters = reflex_filters(crate='client')
        missed = sorted(n for n, f in readers.items() if not covered(n, f, filters))
        self.assertEqual(missed, [], 'tools/guard.sh runs none of these client tests, and each reads docs/QUEUE.md')
        script = '\n'.join(l for l in GUARD.read_text().splitlines() if '-p client' not in l)
        self.assertEqual([n for n, f in readers.items() if not covered(n, f, reflex_filters(script, 'client'))],
                         ['the_handoff_s_play_line_is_the_pin'])

    def test_a_filter_dropped_from_the_script_is_named(self):
        script = GUARD.read_text().replace(' successor', '')
        readers = queue_readers()
        missed = [n for n, f in readers.items() if n not in LEFT and not covered(n, f, reflex_filters(script))]
        self.assertIn('a_battery_past_its_trigger_has_its_successor_in_the_queue', missed)


def debug_library_lines(script=None):
    """`(line, gated)` for each line of `tools/guard.sh` that runs the sim's
    library tests on the debug profile (no `${PROFILE[@]}`), `gated` when
    it runs only under `--built`."""
    text = (script if script is not None else GUARD.read_text())
    return [(l, l.lstrip().startswith('if [ -n "$BUILT" ]'))
            for l in code(text).splitlines()
            if re.search(r'cargo test -q -p sim --lib\b', l) and 'PROFILE' not in l]


class TheGuardStep(unittest.TestCase):
    """Item 5096 (DECISIONS 177 §6): the gate's guard step (`guard.sh
    --built`) runs the sim's library in debug, where its `debug_assert`s
    stand, and the reflex (no `--built`) stays seconds and does not."""

    def test_the_built_step_runs_the_sim_library_in_debug_and_the_reflex_does_not(self):
        lines = debug_library_lines()
        self.assertEqual(len(lines), 1, f'one debug sim --lib line in tools/guard.sh: {lines}')
        self.assertTrue(lines[0][1], 'the debug sim --lib run is under `--built` alone: the reflex stays seconds')
        self.assertIn('BUILT=1', GUARD.read_text().split('PROFILE=(--release)')[1].splitlines()[0])

    def test_an_ungated_or_dropped_run_is_named(self):
        text = GUARD.read_text()
        ungated = text.replace('if [ -n "$BUILT" ] && [ -z "$SIM_LEFT" ]; then cargo test -q -p sim --lib',
                               'cargo test -q -p sim --lib')
        self.assertFalse(debug_library_lines(ungated)[0][1])
        dropped = '\n'.join(l for l in text.splitlines() if 'cargo test -q -p sim --lib' not in l)
        self.assertEqual(debug_library_lines(dropped), [])


class TheGuardStepOffTheSim(unittest.TestCase):
    """DECISIONS 197 §2 (item 5363): `--built --sim-left`, which a lane
    gate passes where it leaves the sim crate's release binaries, leaves the
    debug library too; nothing else of the guard step moves."""

    def test_sim_left_gates_the_debug_library_alone(self):
        lines = debug_library_lines()
        self.assertIn('[ -z "$SIM_LEFT" ]', lines[0][0])
        text = code(GUARD.read_text())
        self.assertEqual([l for l in text.splitlines() if '$SIM_LEFT' in l], [lines[0][0]])
        # Read only after `--built`: the reflex never takes it.
        setter = [l for l in text.splitlines() if 'SIM_LEFT=1' in l]
        self.assertEqual(setter, ['if [ -n "$BUILT" ] && [ "$1" = "--sim-left" ]; then SIM_LEFT=1; shift; fi'])
        self.assertLess(text.index('BUILT=1'), text.index(setter[0]))


def lane_pin_lines(script=None):
    """The filters of each line of `tools/guard.sh` that runs a lane's own
    pins: under `--built` and `RON_LANE` both, on the release profile."""
    text = (script if script is not None else GUARD.read_text())
    out = []
    for line in text.splitlines():
        m = re.match(r'if \[ -n "\$BUILT" \] && \[ -n "\$RON_LANE" \]; then cargo test -q --release -p rondata --lib -- (.*?); fi$', line)
        if m:
            out.append(m.group(1).split())
    return out


class ALaneSOwnPins(unittest.TestCase):
    """The pass of 2026-12-08 (DECISIONS 180 §3): a lane's gate runs its own
    cheap pins in the guard step, before the release step's half hour.
    Three landings of one tranche named a packet only after that step."""

    def gate(self):
        import importlib.util
        spec = importlib.util.spec_from_file_location('release_gate', ROOT / 'tools/release_gate.py')
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def test_the_guard_step_runs_the_lane_pins_less_the_driver_s(self):
        gate = self.gate()
        lines = lane_pin_lines()
        self.assertEqual(len(lines), 1, 'one lane-pins line in tools/guard.sh')
        drivers = {'diff::floors::', gate.CENSUS_PIN}
        want = [p for p in gate.LANE_PINS if p not in drivers]
        self.assertEqual(sorted(lines[0]), sorted(want))
        self.assertGreaterEqual(len(want), 5)
        # None of them is forgiven on a lane: a red here is the worker's.
        for name in want:
            self.assertNotIn(name.rsplit('::', 1)[-1], gate.COMMANDERS_LINES)

    def test_a_dropped_pin_or_an_ungated_line_is_named(self):
        text = GUARD.read_text()
        dropped = text.replace(' every_packet_is_wired_to_its_game_or_named', '')
        self.assertNotIn('every_packet_is_wired_to_its_game_or_named', lane_pin_lines(dropped)[0])
        ungated = text.replace('if [ -n "$BUILT" ] && [ -n "$RON_LANE" ]; then cargo test -q --release',
                               'if [ -n "$BUILT" ]; then cargo test -q --release')
        self.assertEqual(lane_pin_lines(ungated), [])


if __name__ == '__main__':
    unittest.main()
