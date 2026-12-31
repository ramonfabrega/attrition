"""Authored child output for the gate and runtime policy tests."""
import functools
import sys
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

from offline_tests import suite_name, worker_batches


class _FixtureOutput:
    """Label each text line even when print writes the newline separately."""

    def __init__(self, stream):
        self.stream = stream
        self.at_start = True

    def write(self, text):
        for part in text.splitlines(keepends=True):
            if self.at_start:
                self.stream.write('[mock gate] ')
            self.stream.write(part)
            self.at_start = part.endswith(('\r', '\n'))
        return len(text)

    def flush(self):
        self.stream.flush()


def host_read_once(gate):
    """For a suite's `setUpModule`: what a mock gate prints of the live host is read the
    first time and given again. Four `ps` a gate, before and after its steps, were a third of
    the time of the suites that stand up some 250 (item 5783); no test reads their numbers."""
    for name in ('host_top', 'host_threads', 'host_lease'):
        once = patch.object(gate, name, functools.cache(getattr(gate, name)))
        once.start()
        unittest.addModuleCleanup(once.stop)


class MockGateCase(unittest.TestCase):
    def setUp(self):
        super().setUp()
        # Inner captures still see the literal output they assert against.
        self.enterContext(redirect_stdout(_FixtureOutput(sys.stdout)))


CLOCK_LOG = """\
     Running tests/clock.rs (target/release/deps/clock-abc123)

running 1 test
test the_great_lakes_lobby_plays_under_the_clock_s_ceilings ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 9.98s
"""


def merge_pins_log(passed, ignored=()):
    n = len(passed) + len(ignored)
    return ('     Running unittests src/lib.rs (target/release/deps/rondata-abc123)\n\n'
            f'running {n} test{"s" if n != 1 else ""}\n'
            + ''.join(f'test {name} ... ok\n' for name in passed)
            + ''.join(f'test {name} ... ignored, manual\n' for name in ignored)
            + f'\ntest result: ok. {len(passed)} passed; 0 failed; {len(ignored)} ignored; '
              '0 measured; 12 filtered out; finished in 0.22s\n')


def offline_log():
    lines = []
    total = 0
    for batch in worker_batches(6):
        for entry in batch:
            mod = suite_name(entry)
            suffix = '_' + entry.split('#', 1)[1].replace('/', '_') if '#' in entry else ''
            lines.append(f'test_case{suffix} ({mod}.Sample.test_case{suffix}) ... ok')
        lines.extend([f'Ran {len(batch)} test{"s" if len(batch) != 1 else ""} in 0.01s', '', 'OK'])
        total += len(batch)
    lines.append(f'Offline tests: {total} ran in 0.35s with 6 workers, 0 skipped')
    return '\n'.join(lines) + '\n'


def write_check_log(gate, command, kwargs):
    if gate.is_clock(command):
        Path(kwargs['log']).write_text(CLOCK_LOG)
    elif gate.is_merge_pins(command):
        Path(kwargs['log']).write_text(merge_pins_log(gate.MERGE_PINS))
    elif gate.step_name(command) == 'offline':
        Path(kwargs['log']).write_text(offline_log())
