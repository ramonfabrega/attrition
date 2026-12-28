"""The kill guard (Loop 3392, 3394; the forty-seventh pass): a PreToolUse hook
that refuses a Bash command signalling processes by name. A subagent's
`pkill -f "<pattern>" -n` sent SIGTERM to every process whose arguments held
`-n` — every rustc, every budgeted test, every shell with a `grep -n` — for
four and a half minutes (docs/audit/2026-10-21-signals-3392-3394.md); parked
1713's prose rule ("never pkill -f") had stood for a month. Wiring it into
`.claude/settings.json` beside `pollguard.py` is Ramon's line to add: the
classifier refuses a session's edit of its own hooks."""
import importlib.util
import json
import pathlib
import subprocess
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
GUARD = ROOT / 'tools' / 'killguard.py'
spec = importlib.util.spec_from_file_location('killguard', GUARD)
killguard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(killguard)


class TheKillGuard(unittest.TestCase):
    def test_the_incident_s_line_is_refused_for_its_stray_option(self):
        cmd = ('until grep -q "^batch" res.txt; do sleep 10; '
               'pkill -f "debug/deps/sweep_u_z-a19 unit_find_path" -n 2>/dev/null; sleep 1; done')
        why = killguard.offence(cmd)
        self.assertIsNotNone(why)
        self.assertIn('-n', why)

    def test_pkill_by_pattern_and_killall_are_refused(self):
        self.assertIsNotNone(killguard.offence('pkill -f "mutate.py --batch"'))
        self.assertIsNotNone(killguard.offence('killall rustc'))
        self.assertIsNotNone(killguard.offence('ls; pgrep -f foo -n | head'))

    def test_a_kill_by_pid_and_a_plain_pgrep_pass(self):
        for cmd in ('kill 12345', 'kill -TERM 12345', 'pgrep -f "mutate.py --batch"',
                    'pgrep -n -f sweep_u_z', 'pkill -P 4242', 'git log --oneline -n 3',
                    'grep -n pkill docs/LOOP.md', 'echo "pkill -f is banned"'):
            self.assertIsNone(killguard.offence(cmd), cmd)

    def test_a_loop_that_waits_on_a_name_is_refused(self):
        # The pass of 2026-12-25: builders N and T, each verbatim, 21 minutes
        # apart. Each matched the other's `zsh -c` line and stood 40 hours.
        for cmd in ('until ! pgrep -f "tools/pass_acts.sh" >/dev/null; do sleep 10; done; echo clear',
                    'until ! pgrep -f "tools/pass_acts.sh" >/dev/null; do sleep 15; done; echo clear'):
            why = killguard.offence(cmd)
            self.assertIsNotNone(why, cmd)
            for word in ('2026-12-25', 'forty hours', 'each other', 'zsh tools/wait_on.sh --pid <pid>',
                         '--line <file> <regex>'):
                self.assertIn(word, why)

    def test_every_spelling_of_that_condition_is_refused(self):
        for cmd in ('while pgrep -f gate_run >/dev/null; do sleep 5; done',
                    'cd /tree\nwhile pgrep -fl gate_run | grep -v snapshot\ndo sleep 5\ndone',
                    'until grep -q "^done" log && ! pgrep -f "tmp/dev.ts" >/dev/null; do sleep 2; done',
                    'while sleep 5; /usr/bin/pgrep -n -f gate; do :; done',
                    'while [ -n "$(pgrep -f gate_run)" ]; do sleep 5; done',
                    'until [ -z $(pgrep -f gate_run) ]; do sleep 5; done',
                    'until [ -z `pgrep -f gate_run` ]; do sleep 5; done',
                    'if true; then until ! { pgrep -f gate; }; do sleep 5; done; fi',
                    "nohup zsh -c 'until ! pgrep -f gate; do sleep 5; done' &",
                    'zsh <<E\nuntil ! pgrep -f gate; do sleep 5; done\nE',
                    "# don't stop\nuntil ! pgrep -f gate; do sleep 5; done"):
            self.assertIsNotNone(killguard.offence(cmd), cmd)

    def test_what_is_no_wait_on_a_name_passes(self):
        for cmd in ('pgrep -fl pass_acts | head; date', 'pgrep -f pass_acts >/dev/null && echo acts',
                    'until ! pgrep -x cargo >/dev/null; do sleep 5; done',
                    'until ! pgrep riseofnations; do sleep 5; done',
                    'while kill -0 4242 2>/dev/null; do sleep 5; done; pgrep -f gate',
                    'while read -r pat; do pgrep -f "$pat"; done < pats.txt',
                    'echo "until ! pgrep -f gate; do sleep 5; done"',
                    'echo until ! pgrep -f gate',
                    "grep -rn 'while pgrep -f' tools",
                    'until grep -q "pgrep -f" log; do sleep 5; done',
                    'zsh tools/wait_on.sh --pid 4242 --ceiling 600',
                    "cat > notes.md <<'E'\nuntil ! pgrep -f gate; do sleep 5; done\nE\ndate"):
            self.assertIsNone(killguard.offence(cmd), cmd)

    def test_a_command_after_a_gate_takes_its_exit_and_is_refused(self):
        # The driver of 2026-12-27, in the background lane: gate-5683 was red
        # and the compound exited `tail`'s 0.
        for cmd in ('zsh tools/gate_run.sh HEAD ~/g/gate-5683.log --scope last --test-threads 8; tail -1 ~/g/gate-5683.log',
                    'cd /tree && zsh tools/gate_run.sh HEAD g.log > run.log 2>&1; tail -1 g.log',
                    'zsh tools/gate_run.sh HEAD g.log\ntail -1 g.log',
                    'zsh tools/gate_run.sh HEAD g.log && echo green; date',
                    # The tranche of 2026-12-23: the exit printed, and the harness's still 0.
                    'zsh tools/gate_run.sh HEAD g.log; echo "runner exit $?"',
                    'RON_INSTALL=/g python3 tools/release_gate.py /g --lane \\\n  --tests ai:: > g.log 2>&1; tail -3 g.log',
                    "nohup zsh -c 'zsh tools/gate_run.sh HEAD g.log; tail -1 g.log' &"):
            why = killguard.offence(cmd)
            self.assertIsNotNone(why, cmd)
            for word in ('`&&`', 'nothing', 'exit', '2026-12-27'):
                self.assertIn(word, why)

    def test_a_gate_that_keeps_its_exit_passes(self):
        for cmd in ('zsh tools/gate_run.sh HEAD g.log --scope last --test-threads 8',
                    'cd /tree; zsh tools/gate_run.sh HEAD g.log > run.log 2>&1',
                    'zsh tools/gate_run.sh HEAD g.log &> run.log && python3 tools/handover.py push g.log',
                    'zsh tools/gate_run.sh HEAD g.log;',
                    'zsh tools/gate_run.sh HEAD g.log > /dev/null 2>&1; zsh tools/gate_wait.sh g.log',
                    'grep -n "" tools/release_gate.py | head; date',
                    'zsh tools/gate_run.sh HEAD g.log > run.log 2>&1 &\necho started',
                    'if zsh tools/gate_run.sh HEAD g.log; then echo green; fi',
                    # A lane's own line, by which 105 gates of three days ran: the exit is said.
                    'python3 tools/release_gate.py /g --lane --tests ai:: \\\n  held:: > g.log 2>&1; echo "gate exit $?"; grep Lane g.log',
                    'python3 tools/release_gate.py /g --lane > g.log 2>&1; e=$?; echo "gate $e"',
                    'python3 tools/release_gate.py --help; date',
                    'grep -n sha tools/gate_run.sh; date', 'zsh tools/gate_wait.sh g.log',
                    'git log -3 -- tools/release_gate.py; date',
                    "cat > n.md <<'E'\nzsh tools/gate_run.sh HEAD g.log; tail -1 g.log\nE\ndate",
                    'echo "zsh tools/gate_run.sh HEAD g.log; tail"'):
            self.assertIsNone(killguard.offence(cmd), cmd)

    def test_the_hook_denies_through_its_json(self):
        payload = json.dumps({'tool_input': {'command': 'pkill -f sweep -n'}, 'session_id': 't'})
        out = subprocess.run([sys.executable, str(GUARD)], input=payload, capture_output=True, text=True)
        self.assertEqual(out.returncode, 0)
        decision = json.loads(out.stdout)['hookSpecificOutput']
        self.assertEqual(decision['permissionDecision'], 'deny')
        payload = json.dumps({'tool_input': {'command': 'kill 4242'}, 'session_id': 't'})
        out = subprocess.run([sys.executable, str(GUARD)], input=payload, capture_output=True, text=True)
        self.assertEqual((out.returncode, out.stdout), (0, ''))


if __name__ == '__main__':
    unittest.main()
