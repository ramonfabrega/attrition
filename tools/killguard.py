#!/usr/bin/env python3
"""Refuse a Bash command that signals processes by name (a PreToolUse hook).

**Why this exists.** On 2026-10-20 a sweep lane's subagent ran, every eleven
seconds for four and a half minutes,

    pkill -f "debug/deps/sweep_u_z-a19… unit_find_path" -n

macOS `pkill` stops reading options at its first operand, so the trailing `-n`
became a second pattern and `-f` matched it against every process's whole
argument list: every `rustc` (`--crate-name`), every budgeted test (`nice -n`,
`--nocapture`) and every Claude Code shell whose command held a `grep -n` got
SIGTERM. Two lanes reported it as two different faults — "release builds
SIGTERM'd from outside" and "check.sh dies with exit 144 while waiting for
admission" — and the admission budget was suspected for a day
(`docs/audit/2026-10-21-signals-3392-3394.md`). Parked 1713's rule, "kill a
gate by its pid, never `pkill -f`", had been prose for a month.

**The shape.** Five refusals, each an incident's own:
  - `killall <name>` and `pkill -f <pattern>`: a signal by name reaches other
    lanes' processes on a shared box; kill by pid (`kill <pid>`, `pkill -P`).
  - `pgrep`/`pkill` with an option token after the first operand: that token
    is a second pattern, not an option, on macOS.
  - a loop whose condition reads `pgrep -f` (`until ! pgrep -f X; do sleep …`):
    two waiters whose shells hold the same words match each other and neither
    ever ends. Builders N and T of the pass of 2026-12-25 stood forty hours so.
    `tools/wait_on.sh` waits on a pid or a log's line, under a ceiling.
  - a command after a gate, by `;` or on the next line: the line's exit is
    then that command's. The driver of 2026-12-27 ran `gate_run.sh …; tail -1
    <log>` in the background lane, read exit 0 on a red gate and wrote GREEN;
    2026-12-23's ended `; echo "runner exit $?"`. **`release_gate.py` followed
    by a command that reads `$?` passes**: a lane's gate is run so (105
    lines of the three days before this rule), and it says the exit. So does
    `gate_wait.sh`, whose exit is the gate's.
A `pgrep` that only reads passes; so does `kill` with a pid, and any mention
of these words that is not a command (an `echo`, a `grep`).

**Wiring.** `.claude/settings.json`, beside `tools/pollguard.py`'s line:
    g="${CLAUDE_PROJECT_DIR:-$PWD}/tools/killguard.py"; [ -f "$g" ] || exit 0; python3 "$g"
The classifier refuses a session's edit of its own hooks, so that line is
the user's to add (the forty-seventh pass, DECISIONS 86).
"""

import itertools
import json
import re
import shlex
import sys

SEPARATORS = {';', '&&', '||', '|', '&', '(', ')', '{', '}', 'do', 'then', 'else', 'done', 'fi'}
KILLERS = ('pkill', 'pgrep', 'killall')
SHELLS = ('zsh', 'bash', 'sh')
# The words after which the shell reads a command, beside its punctuation.
OPENERS = ('if', 'then', 'elif', 'else', 'do', 'while', 'until', '{', '!', 'time', 'nohup', 'command', 'exec', 'eval')
PUNCTUATION = ';&|()\n'
HEREDOC = re.compile(r'(?<!<)<<-?[ \t]*([\'"]?)(\w+)\1')
GATES = ('gate_run.sh', 'release_gate.py')
# What may stand between a command's start and the gate it runs.
RUNS = re.compile(r'\w+=.*|-.*|(?:.*/)?(?:python[\d.]*|zsh|bash|sh|env|nice|caffeinate)|' + '|'.join(
    re.escape(w) for w in OPENERS), re.S)
CLOSERS = ('}', 'done', 'fi')
SUBSTITUTION = re.compile(r'\$\((.*)\)|`([^`]*)`', re.S)


def _commands(command):
    """The argument lists of every simple command in `command`, split on the
    shell's separators; a line shlex cannot read is split on whitespace."""
    try:
        tokens = shlex.split(command, posix=True)
    except ValueError:
        tokens = command.split()
    out, cur = [], []
    for tok in tokens:
        if tok in SEPARATORS or tok.endswith(';'):
            if tok.endswith(';') and tok not in SEPARATORS:
                cur.append(tok[:-1])
            if cur:
                out.append(cur)
            cur = []
        else:
            cur.append(tok)
    if cur:
        out.append(cur)
    return out


def _without_heredocs(command):
    """`command` with each heredoc's text dropped, unless a shell reads it:
    a file or a program written from one runs nothing by its words."""
    lines = command.split('\n')
    ends = {line.strip() for line in lines}
    out, until = [], None
    for line in lines:
        if until is not None:
            if line.strip() == until:
                until = None
            continue
        opening = HEREDOC.search(line)
        if opening and opening.group(2) in ends:
            if any(word.rsplit('/', 1)[-1] in SHELLS for word in line.split()):
                line = line.replace(opening.group(0), ' ')
            else:
                until = opening.group(2)
        out.append(line)
    return '\n'.join(out)


def _tokens(command):
    """`(word, whether the shell reads a command there)` for each word and
    each run of punctuation, a newline being punctuation. Where the quotes
    do not close, they are not read."""
    lexer = shlex.shlex(command, posix=True, punctuation_chars=PUNCTUATION)
    lexer.whitespace, lexer.whitespace_split, lexer.commenters = ' \t\r', True, ''
    try:
        words = list(lexer)
    except ValueError:
        words = re.findall(r'[;&|()\n]+|[^\s;&|()]+', command)
    out, opens = [], True
    for word in words:
        out.append((word, opens))
        opens = (word != '' and not word.strip(PUNCTUATION)) or (opens and word in OPENERS)
    return out


def _pgrep_f(tokens):
    """The `pgrep` with `-f` that a loop's condition runs, or None: as a
    command of its own, or inside a `$(…)` or a backquoted word."""
    for i, (word, opens) in enumerate(tokens):
        if (opens or word.startswith('`')) and word.lstrip('`').rsplit('/', 1)[-1] == 'pgrep':
            args = []
            for arg, _ in tokens[i + 1:]:
                if not arg.strip(PUNCTUATION):
                    break
                args.append(arg)
            if any(re.match(r'-[A-Za-z]*f', arg) for arg in args):
                return ' '.join(['pgrep'] + args)
        found = SUBSTITUTION.search(word)
        inner = found and _pgrep_f(_tokens(found.group(1) or found.group(2) or ''))
        if inner:
            return inner
    return None


def wait_on_a_name(command):
    """The `pgrep -f …` in the condition of an `until` or a `while` of
    `command`, or of a `zsh -c '…'` in it; None when there is none."""
    tokens = _tokens(_without_heredocs(command))
    for i, (word, opens) in enumerate(tokens):
        if opens and word in ('until', 'while'):
            end = next((j for j in range(i + 1, len(tokens)) if tokens[j] == ('do', True)), len(tokens))
            found = _pgrep_f(tokens[i + 1:end])
            if found:
                return found
        if opens and word.rsplit('/', 1)[-1] in SHELLS:
            for (option, _), (script, _) in zip(tokens[i + 1:], tokens[i + 2:]):
                if not option.startswith('-'):
                    break
                if re.match(r'-[a-z]*c$', option):
                    found = wait_on_a_name(script)
                    if found:
                        return found
    return None


def after_a_gate(command):
    """`(the gate's script, the command that takes its exit)` where a line
    runs a gate and then another command, by `;` or a newline; None when the
    gate's exit is the line's, or is read (an `if`, an `||`, the
    background)."""
    tokens = _tokens(_without_heredocs(command.replace('\\\n', ' ')))
    start = 0
    for i, (word, opens) in enumerate(tokens):
        if opens and (i == 0 or not tokens[i - 1][1] or tokens[i - 1][0] not in OPENERS):
            start = i
        name = word.rsplit('/', 1)[-1]
        before = [w for w, _ in tokens[start:i]]
        if opens and name in SHELLS:
            for (option, _), (script, _) in zip(tokens[i + 1:], tokens[i + 2:]):
                if not option.startswith('-'):
                    break
                if re.match(r'-[a-z]*c$', option):
                    found = after_a_gate(script)
                    if found:
                        return found
        if name not in GATES or not all(RUNS.fullmatch(w) for w in before):
            continue
        for j in range(i + 1, len(tokens)):
            tok, last = tokens[j][0], tokens[j - 1][0]
            if tok in ('--help', '-h'):
                break
            if tok.strip(PUNCTUATION):
                continue
            following = next((k for k in range(j + 1, len(tokens)) if tokens[k][0].strip(PUNCTUATION)), None)
            if tok == '&' and (last.endswith('>') or (following == j + 1 and tokens[following][0].startswith('>'))):
                continue  # `2>&1`, `&> file`
            if '||' in tok or (tok.strip('\n') == '&') or following is None:
                break
            if not re.search(r'[;\n]', tok) or tokens[following][0] in CLOSERS:
                continue
            if tokens[following][0] in ('then', 'do'):
                break
            rest = [w for w, _ in itertools.takewhile(lambda t: t[0].strip(PUNCTUATION), tokens[following:])]
            if (name == 'release_gate.py' and any('$?' in w for w in rest)) or any(
                    w.endswith('gate_wait.sh') for w in rest):
                break
            return name, ' '.join(rest)
    return None


def offence(command):
    """Why `command` is refused, or None."""
    for argv in _commands(command):
        name = argv[0].rsplit('/', 1)[-1] if argv else ''
        if name not in KILLERS:
            continue
        if name == 'killall':
            return (f"`killall {' '.join(argv[1:])}` signals by name and reaches other lanes' processes; "
                    "kill by pid (`kill <pid>`) — parked 1713, Loop 3392/3394")
        args = argv[1:]
        first_operand = next((i for i, a in enumerate(args) if not a.startswith('-')), None)
        options = args[:first_operand] if first_operand is not None else args
        if first_operand is not None:
            stray = [a for a in args[first_operand + 1:] if a.startswith('-')]
            if stray:
                return (f"`{name}` reads `{stray[0]}` after its first operand as a SECOND PATTERN, not an option "
                        f"(macOS stops option parsing at the first operand): on 2026-10-20 `pkill -f <pattern> -n` "
                        "sent SIGTERM to every process whose arguments held `-n` — every rustc and every "
                        "budgeted test on the box (docs/audit/2026-10-21-signals-3392-3394.md). Put the options "
                        "first, or kill by pid")
        if name == 'pkill' and any(a == '-f' or (a.startswith('-') and not a.startswith('--') and 'f' in a[1:])
                                   for a in options):
            return ("`pkill -f` signals every process whose arguments match, on a box other lanes share; "
                    "kill a gate by its `Gate pid:` and a test by its pid (parked 1713, Loop 3392/3394)")
    waits = wait_on_a_name(command)
    if waits:
        return (f"a loop waits on `{waits}`, a name and not a process: `-f` matches every other shell whose command "
                "line holds the same words, so two waiters wait on each other and neither ends. On 2026-12-25 two "
                "builders of a pass did, and stood forty hours after the run they waited on had exited. Wait on "
                "what was started, under a ceiling: `zsh tools/wait_on.sh --pid <pid>`, or "
                "`zsh tools/wait_on.sh --line <file> <regex>`")
    gate = after_a_gate(command)
    if gate:
        return (f"`{gate[1][:60]}` stands after `{gate[0]}`, so the line's exit is its own and never the gate's: on "
                "2026-12-27 a `; tail -1 <log>` read exit 0 on a red gate and GREEN was written from it. Follow a gate "
                "with `&&` or with nothing: `gate_run.sh` prints its `gate exit <n>` line as its last act, and a log "
                "is read in the next call")
    return None


def main():
    try:
        payload = json.load(sys.stdin)
    except Exception:
        return 0  # Never break a tool call over our own parse failure.
    command = (payload.get('tool_input') or {}).get('command') or ''
    why = offence(command)
    if why is None:
        return 0
    print(json.dumps({'hookSpecificOutput': {'hookEventName': 'PreToolUse',
                                             'permissionDecision': 'deny',
                                             'permissionDecisionReason': 'Kill guard: ' + why}}))
    return 0


if __name__ == '__main__':
    sys.exit(main())
