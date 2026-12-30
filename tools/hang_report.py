#!/usr/bin/env python3
"""What a step was doing when its timeout stopped it.

`resource_budget.py` prints `report` at a timeout, before it kills the step:
the step's live processes; whether the hang is a wait for the host's budget
(a supervisor inside the step that is not admitted), which is no test at all;
the leases that hold the host's slots; and a one-second `sample` of the test
binary, or of the youngest leaf where no test binary is alive.
`tools/pregate.py` prints `unfinished` of the step's logs after it.

Why (the pass of 2026-12-25, evening): lane 5574's pre-gate hung in its
offline step to the 1,800 s timeout and printed only that it had; the same
suite then passed in 19 s, and what hung is not known.
`tools/explore/test_hang_report.py`.
"""
import os
import re
import subprocess
import sys

SAMPLE = '/usr/bin/sample'
SAMPLE_LINES = 60
TEST_BINARY = re.compile(r'/deps/[\w-]+-[0-9a-f]{16}\Z')
SLOW = re.compile(r'test (.+?) has been running for over \d+ seconds')
STARTED = re.compile(r'test (.+?) \.\.\. ?(.*)')
VERDICT = re.compile(r'(?:ok|FAILED|ignored)\b')
UNITTEST = re.compile(r'\w+ \(([\w.]+)\)(?: \.\.\. .*)?\Z')
UNITTEST_END = re.compile(r'Ran \d+ tests? in ')


def unfinished(text):
    """The tests a log shows started and not finished. libtest names one at
    sixty seconds, and one it starts alone on its thread; unittest (`-v`)
    names each as it starts, so its last is open until `Ran N tests`."""
    slow, open_libtest, open_unittest = {}, None, None
    for line in text.splitlines():
        if m := SLOW.match(line):
            slow[m.group(1)] = True
        elif line.startswith('test result: '):
            slow, open_libtest = {}, None
        elif m := STARTED.match(line):
            done = VERDICT.match(m.group(2))
            open_libtest = None if done else m.group(1)
            if done:
                slow.pop(m.group(1), None)
        elif UNITTEST_END.match(line):
            open_unittest = None
        elif m := UNITTEST.match(line):
            open_unittest = m.group(1)
        elif open_libtest and VERDICT.match(line):
            slow.pop(open_libtest, None)
            open_libtest = None
    return list(dict.fromkeys([*slow, *(t for t in (open_libtest, open_unittest) if t)]))


def processes():
    """`{pid: (parent, seconds or `ps`' own elapsed word, command)}`."""
    rows = subprocess.run(['ps', '-axww', '-o', 'pid=,ppid=,etime=,args='], capture_output=True, text=True, timeout=20)
    out = {}
    for line in rows.stdout.splitlines():
        pid, parent, etime, args = line.split(None, 3) if len(line.split(None, 3)) == 4 else (*line.split(None, 2), '')
        out[int(pid)] = (int(parent), etime, args)
    return out


def tree(table, root):
    """`root` and every descendant, parents first."""
    children = {}
    for pid, (parent, _, _) in table.items():
        children.setdefault(parent, []).append(pid)
    out, todo = [], [root]
    while todo:
        pid = todo.pop(0)
        if pid in table and pid not in out:
            out.append(pid)
            todo += sorted(children.get(pid, []))
    return out, children


def sampled(pid):
    """The call graph of a one-second sample, cut at `SAMPLE_LINES`."""
    got = subprocess.run([SAMPLE, str(pid), '1', '-mayDie'], capture_output=True, text=True, timeout=30)
    lines = got.stdout.splitlines()
    start = next((i for i, line in enumerate(lines) if line.startswith('Call graph:')), None)
    if start is None:
        return [f'no sample: {(got.stderr or got.stdout).strip()[-200:] or "no output"}']
    end = next((i for i, line in enumerate(lines[start:], start) if line.startswith('Total number in stack')), len(lines))
    graph = [line[:200] for line in lines[start:end] if line.strip()]
    return graph[:SAMPLE_LINES] + ([f'... {len(graph) - SAMPLE_LINES} more lines'] if len(graph) > SAMPLE_LINES else [])


def leases(directory):
    """The host's seats by right and lent, as held, and each lease's own record."""
    import resource_budget
    by_right, lent = resource_budget.status(directory), resource_budget.lent(directory)
    owners = {s['owner'].get('lease'): s['owner'] for s in by_right + lent if isinstance(s['owner'], dict)}
    return len(by_right), len(lent), list(owners.values())


def lines(root, directory, table):
    import resource_budget
    live, children = tree(table, root)
    say = [f'{len(live)} processes of this step were alive when its timeout stopped it:']
    say += [f'  {pid} ({table[pid][1]}) {table[pid][2][:300]}' for pid in live]
    held, lent, owners = leases(directory)
    # A supervisor with no child and no lease has not been admitted.
    waits = [pid for pid in live if re.match(r'\S*[Pp]ython\S* \S*resource_budget\.py\b', table[pid][2])
             and pid not in {owner.get('supervisor_pid') for owner in owners} and not children.get(pid)]
    if waits:
        say.append(f"this is a wait for the host's budget, and no test: process {', '.join(map(str, waits))} "
                   'of the step is a supervisor not admitted')
    else:
        say.append("no process of this step waits for the host's budget: what hung is the step's own")
    # The nested supervisor may ask another directory than this step's.
    asked = [m.group(1) for pid in waits if (m := re.search(r'--directory (\S+)', table[pid][2]))]
    if asked and asked[0] != str(directory):
        held, lent, owners = leases(asked[0])
    say.append(f'{held} of {resource_budget.CPU} slots held' + (f' and {lent} lent' if lent else '')
               + (', admission off' if resource_budget.admission_off() else '') + (':' if owners else ''))
    say += [f'  {resource_budget.describe_holder(owner)[:400]}' for owner in owners]
    binaries = [pid for pid in live if TEST_BINARY.search(table[pid][2].split(' ', 1)[0])]
    leaves = [pid for pid in live if not children.get(pid)]
    for pid, what in [(p, 'the test binary') for p in binaries[:2]] or [(p, 'no test binary is alive; the last leaf')
                                                                       for p in leaves[-1:]]:
        say.append(f'sample of {pid} ({what}): {table[pid][2][:200]}')
        say += [f'  {line}' for line in sampled(pid)]
    return say


def report(root, directory, table=processes):
    """Printed to stderr; a report that cannot be made says so and changes
    nothing of the run's exit."""
    try:
        for line in lines(root, directory, table()):
            print(f'hang report: {line}', file=sys.stderr)
    except Exception as error:  # an instrument's failure is never the run's
        print(f'hang report: not made ({error!r})', file=sys.stderr)
    sys.stderr.flush()


if __name__ == '__main__':
    if len(sys.argv) != 2 or not os.path.isfile(sys.argv[1]):
        sys.exit('usage: hang_report.py <a step\'s log>: the tests it shows started and not finished')
    with open(sys.argv[1], errors='replace') as log:
        print('\n'.join(unfinished(log.read())))
