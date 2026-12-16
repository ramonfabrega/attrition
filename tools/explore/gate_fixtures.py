"""Authored Cargo output for the gate and runtime policy tests."""
from pathlib import Path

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


def write_check_log(gate, command, kwargs):
    if gate.is_clock(command):
        Path(kwargs['log']).write_text(CLOCK_LOG)
    elif gate.is_merge_pins(command):
        Path(kwargs['log']).write_text(merge_pins_log(gate.MERGE_PINS))
