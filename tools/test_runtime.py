"""Process-local allocator policy for test children; no host configuration edits."""
import os
import sys

# Concurrent library CPU slots on the shared host and on an explicitly
# requested quiet-host run. The other release binaries use --test-threads.
DEFAULT_LIBRARY_SLOTS = 8
QUIET_LIBRARY_SLOTS = 12
# Beside the shared host's eight, the seats the library asks of the host while it
# leaves them idle (item 5779): twelve in all, `resource_budget.LEND_TO` allowing.
LENT_LIBRARY_SLOTS = QUIET_LIBRARY_SLOTS - DEFAULT_LIBRARY_SLOTS


# `coverage`'s compared pin: its own walk of every window, and the reader of the
# windows' rows, which walks what has none (item 5780) and may then be as long.
WINDOW_TESTS = ('diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned',
                'diff::coverage_rows::every_parsed_field_is_compared_by_a_widening_or_pinned')


def bounded_test(name):
    """Measured repeated walks; other isolated tests keep the system policy."""
    return name in WINDOW_TESTS or name.startswith('diff::third_pair::')


# The coverage walk ran 1613-1693 s in the fifty-eighth tranche's whole
# gates and was killed at resource_budget's default 1800 s in two of the
# fifty-ninth's (green alone in 345 s; Loop 3681): it alone gets an hour
# until a pass measures it.
LONG_TESTS = dict.fromkeys(WINDOW_TESTS, 3600)


def execution_timeout(name):
    """Seconds an isolated test may run; None keeps the budget's default."""
    return LONG_TESTS.get(name)


# **`tools/check.sh test`'s execution timeout** (item 3974): the whole
# rondata lib was killed at the budget's fixed 1800 s (`third_pair::run661`),
# so a standalone test run gets a per-test allowance times the count of timed
# tests its Cargo arguments select, 1800 s the floor. The count is read off
# the lane gate's timings file (`release_gate.TIMINGS`, every rondata release
# test alone; nothing is built or listed to count it), so a selection the file
# cannot see — another package, a test it has not timed — keeps the floor.
# The allowance: the file's 2,108 tests summed 5,056 s alone (2.4 s each,
# 2026-11-07); `check.sh` runs two test threads, about 1.2 s a test, and 2 s
# leaves the build and the slower in-process run their margin. The gate and
# the isolated runner pass no flag and keep the budget's own default.
CHECK_FLOOR_SECONDS = 1800
CHECK_SECONDS_PER_TEST = 2
# **And the seconds the file times them at** (the pass of 2026-12-11): a
# count allows a held-out battery's score test, 200 to 670 s alone, two
# seconds. Three batteries' score tests in one call were five timed tests and
# were killed at the floor with four rows unrun, and the pass's drift step,
# twenty batteries' score tests, went the same way on 2026-12-10. The
# selection's timed seconds, half again for a loaded host, over the build.
CHECK_BUILD_SECONDS = 600
CHECK_TIMED_FACTOR = 1.5
# Cargo options before `--` and libtest options after it whose value is the
# next word, so that value is never read as a test-name filter.
CARGO_VALUED = {'-p', '--package', '--exclude', '-F', '--features', '--target', '--target-dir',
                '--profile', '-j', '--jobs', '--manifest-path', '--test', '--bin', '--example',
                '--bench', '--message-format', '--color', '--config', '-Z', '--lockfile-path'}
LIBTEST_VALUED = {'--test-threads', '--skip', '--format', '--color', '--logfile', '-Z',
                  '--shuffle-seed'}


def timed_names():
    """The tests the lane gate's timings file times, each with its seconds."""
    from release_gate import TIMINGS
    from suite_timings import timed
    try:
        return timed(TIMINGS.read_text())
    except OSError:
        return {}


def selected(cargo_args, names):
    """The `names` a `cargo test` with these arguments (after `test`) would run
    in rondata: libtest's substring filters (`--exact` makes them whole names),
    any one admitting, less `--skip`'s; no filter selects all. Another package
    alone selects none."""
    before, after = (cargo_args[:cargo_args.index('--')], cargo_args[cargo_args.index('--') + 1:]) \
        if '--' in cargo_args else (cargo_args, [])
    packages, excluded, filters, skips = [], [], [], []
    i = 0
    while i < len(before):
        arg = before[i]
        flag, eq, value = arg.partition('=')
        if arg.startswith('-p') and len(arg) > 2 and not arg.startswith('--'):
            flag, eq, value = '-p', '=', arg[2:]
        if flag in CARGO_VALUED:
            if not eq:
                i += 1
                value = before[i] if i < len(before) else ''
            if flag in ('-p', '--package'):
                packages.append(value)
            elif flag == '--exclude':
                excluded.append(value)
        elif not arg.startswith('-'):
            filters.append(arg)
        i += 1
    if (packages and 'rondata' not in packages) or 'rondata' in excluded:
        return []
    exact = False
    i = 0
    while i < len(after):
        arg = after[i]
        flag, eq, value = arg.partition('=')
        if flag in LIBTEST_VALUED:
            if not eq:
                i += 1
                value = after[i] if i < len(after) else ''
            if flag == '--skip':
                skips.append(value)
        elif arg == '--exact':
            exact = True
        elif not arg.startswith('-'):
            filters.append(arg)
        i += 1
    hit = (lambda f, n: f == n) if exact else (lambda f, n: f in n)
    return [n for n in names if (not filters or any(hit(f, n) for f in filters))
            and not any(hit(s, n) for s in skips)]


def check_timeout(command, names):
    """Seconds `check.sh test` may run `command`: the per-test allowance times
    the timed tests it selects, or what the file times them at when `names`
    carries seconds, never under the floor."""
    if command[:2] != ['cargo', 'test']:
        return CHECK_FLOOR_SECONDS
    chosen = selected(command[2:], names)
    allowed = max(CHECK_FLOOR_SECONDS, CHECK_SECONDS_PER_TEST * len(chosen))
    if isinstance(names, dict):
        timed = sum(names[n] for n in chosen)
        allowed = max(allowed, CHECK_BUILD_SECONDS + int(CHECK_TIMED_FACTOR * timed))
    return allowed


# **Where a gate's processes look for a program** (item 5786, DECISIONS 228 §3): a `PATH` of the
# gate's own making in place of its caller's, which is a row of every test's record and differs by
# session. In the runner's order, `~` the user's home. Every binary's record of the whole gates of
# 2026-12-30 looks for `cc`, `date`, `git`, `kill`, `ps`, `python3`, `sh`, `uv` and `zsh`, each found
# before the last entry, and `llvm-objdump` and `llvm-pdbutil`, found in the last alone.
TESTS_PATH = ('~/.cargo/bin', '/opt/homebrew/bin', '~/.local/bin', '~/.bun/bin', '/usr/local/bin', '/usr/bin', '/bin',
              '/usr/sbin', '/sbin', '/opt/homebrew/opt/llvm/bin')


def tests_path(home):
    """`TESTS_PATH` under `home`; without one, its entries go."""
    return ':'.join(entry.replace('~', home) if home else entry for entry in TESTS_PATH if home or entry[0] != '~')


def child_environment(environ=None, *, platform=None, test_name=None, dispatcher=False):
    env = dict(os.environ if environ is None else environ)
    mode = env.get('RON_TEST_ALLOCATOR', 'auto')
    if mode not in ('auto', 'bounded', 'system'):
        raise ValueError('RON_TEST_ALLOCATOR must be auto, bounded or system')
    bounded = mode == 'bounded' or (mode == 'auto' and not dispatcher
                                   and (test_name is None or bounded_test(test_name)))
    if (sys.platform if platform is None else platform) == 'darwin' and bounded:
        # Apple's allocator can retain gigabytes of already-freed large blocks.
        # Reclaim them promptly for competing suites. Preserve explicit overrides;
        # this does not change type isolation, zeroing or corruption checks.
        env.setdefault('MallocLargeCache', '0')
    env['PATH'] = tests_path(env.get('HOME'))
    # Apple's frameworks: this user's id, its text encoding and region, as a login says them. A
    # caller without it (`env -i`) had them read a file of the user's in its place.
    env['__CF_USER_TEXT_ENCODING'] = f'0x{os.getuid():X}:0x0:0x0'
    return env


def allocator_policy(env):
    return {'platform': sys.platform,
            'requested': env.get('RON_TEST_ALLOCATOR', 'auto'),
            'MallocLargeCache': env.get('MallocLargeCache')}
