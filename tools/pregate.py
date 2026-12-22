#!/usr/bin/env python3
"""A lane's reflex before its gate: `zsh tools/guard.sh --pregate [filter ...]`.

It runs the steps of a lane gate that take seconds, from the gate's own list
(`release_gate.before_release`), with two cuts: the offline step leaves out
`offline_tests.HEAVY_SUITES`, and the guard step leaves the sim's debug library.
It runs every step and names each red one, where a gate stops at the first.
The filters are `guard.sh`'s, run on the release profile.

Exit 0 is green, 1 a red step, 2 a step not run: no `RON_INSTALL` (without it
the tests that read the install pass and say nothing), or no release build of
the sim and rondata libraries (it names the build rather than start it).
"""
import os
from pathlib import Path
import sys
import time

import offline_tests
import release_gate as gate

BUILD = 'zsh tools/check.sh test --release -p sim -p rondata --lib --no-run'
LIBRARIES = ('sim', 'rondata')


def steps(install, filters=()):
    """The gate's list, the two slow parts cut."""
    out = []
    for command in gate.before_release(install, sim_left=True):
        name = gate.step_name(command)
        out.append(command + (['--light'] if name == 'offline' else list(filters) if name == 'guard' else []))
    return out


def unbuilt(deps):
    """The libraries of `LIBRARIES` with no release test binary in `deps`: a
    file `<crate>-<hash>` whose dep-info names the crate's `lib.rs`. One older
    than its sources counts as built: Cargo rebuilds what changed, as the
    gate's guard step would, and the gate reuses it."""
    def built(crate):
        return any(f'crates/{crate}/src/lib.rs' in info.read_text(errors='replace').split('\n', 1)[0]
                   for info in deps.glob(f'{crate}-*.d') if info.with_suffix('').is_file())
    return [crate for crate in LIBRARIES if not built(crate)]


def last_line(ran, red, not_run, seconds):
    said = f"red on {', '.join(red)}" if red else 'incomplete' if not_run else 'green'
    heavy = len(offline_tests.HEAVY_SUITES)
    return (f"Pregate: {said} in {seconds:.0f} s. Ran {', '.join(ran)}"
            + (f"; NOT run: {', '.join(not_run)}" if not_run else '')
            + f'. Left to the gate: {heavy} slow offline suites (offline_tests.HEAVY_SUITES), the sim\'s debug '
              'library, the release step and the clock. This is no gate and no verdict to land on.')


def main(argv, *, run=gate.run_logged, deps=None, environ=os.environ):
    install = environ.get('RON_INSTALL')
    if not install or not (Path(install) / 'Data/rules.xml').is_file():
        print(f'Pregate: RON_INSTALL is {install or "not set"}, not an install; nothing ran. Name it: '
              'RON_INSTALL=~/code/fun/attrition/game zsh tools/guard.sh --pregate', flush=True)
        return 2
    env = gate.child_environment(environ)
    for name in ('RON_GUARD_ADMITTED', 'RON_BUDGET_CPU'):
        env.pop(name, None)
    env.update(RON_INSTALL=str(Path(install).resolve()), RON_GATE_RESOURCE_POLICY='1', CARGO_BUILD_JOBS='8',
               RUST_TEST_THREADS='2', RON_LANE='1')
    missing = unbuilt(deps or Path(environ.get('CARGO_TARGET_DIR') or gate.ROOT / 'target') / 'release/deps')
    began = time.monotonic()
    ran, red, not_run = [], [], []
    for command in steps(env['RON_INSTALL'], argv):
        name = gate.step_name(command)
        if name == 'guard' and missing:
            not_run.append(name)
            continue
        ran.append(name)
        if run(command, cwd=gate.ROOT, env=env, check=False).returncode:
            red.append(name)
    if missing:
        print(f"Pregate: no release test build of {' or '.join(missing)}, so the guard step did not run. "
              f'Build it, a minute or two that the gate reuses: {BUILD}', flush=True)
    print(last_line(ran, red, not_run, time.monotonic() - began), flush=True)
    return 1 if red else 2 if not_run else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
