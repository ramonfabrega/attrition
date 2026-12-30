"""tools/handover.py's rules, on authored rosters and a repository made here: no ccc, no row."""
import contextlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import handover  # noqa: E402

TREE = '/repo/.claude/worktrees/replan-pdb'


def row(name, ref, state='done', cwd=TREE, archived=False):
    return {'archived': archived, 'job': {'tempo': 'idle'},
            'session': {'name': name, 'id': ref, 'state': state, 'cwd': cwd, 'pid': 1}}


class CheckTests(unittest.TestCase):
    def test_one_driver_row_passes(self):
        ok, line = handover.check_line([row('steer', 'aaaa0001', 'working')], TREE)
        self.assertTrue(ok)
        self.assertIn('steer aaaa0001', line)

    def test_two_driver_rows_fail_and_name_both(self):
        rows = [row('steer', 'aaaa0001', 'working'), row('commander', 'bbbb0002')]
        ok, line = handover.check_line(rows, TREE)
        self.assertFalse(ok)
        self.assertIn('steer aaaa0001', line)
        self.assertIn('commander bbbb0002', line)
        self.assertIn('handover.py reap', line)

    def test_a_stopped_or_archived_row_cannot_wake_and_is_not_counted(self):
        rows = [row('steer', 'aaaa0001', 'working'), row('commander', 'bbbb0002', 'stopped'),
                row('commander', 'cccc0003', archived=True)]
        self.assertTrue(handover.check_line(rows, TREE)[0])

    def test_a_lane_or_another_tree_s_row_is_not_a_driver_row(self):
        rows = [row('steer', 'aaaa0001', 'working'), row('lane-4200', 'bbbb0002', 'working'),
                row('commander', 'cccc0003', cwd='/elsewhere')]
        self.assertTrue(handover.check_line(rows, TREE)[0])

    def test_no_row_passes(self):
        self.assertTrue(handover.check_line([], TREE)[0])


class StrayTests(unittest.TestCase):
    TABLE = {
        10: (1, 'claude --bg'),                      # the row
        20: (10, '/bin/zsh -c python3 tools/handover.py to commander'),  # this call's shell
        30: (20, 'python3 tools/handover.py to commander'),
        35: (30, 'ps -Ao pid=,ppid=,command='),      # this script's own child
        40: (10, '/bin/zsh -c zsh tools/gate_run.sh abc gate.log'),
        50: (40, 'python3 tools/release_gate.py'),
        60: (1, 'unrelated'),
        70: (10, 'bun /somewhere/server.ts'),        # an MCP server of the harness
        80: (10, 'caffeinate -i -t 300'),
    }

    def test_this_call_and_the_harness_s_own_children_are_not_strays(self):
        table = {k: v for k, v in self.TABLE.items() if k not in (40, 50)}
        self.assertEqual(handover.strays(10, table, 30), [])

    def test_a_gate_under_the_row_is_named(self):
        found = handover.strays(10, self.TABLE, 30)
        self.assertEqual([pid for pid, _ in found], [40])
        self.assertIn('gate_run.sh', found[0][1])

    def test_the_harness_s_file_watcher_is_not_a_stray_and_no_other_git_is_excused(self):
        # As `ps` printed it under fd6f00ab on 2026-12-21, its options cut.
        wrap = '/bin/sh -c exec 3<&0; "$@" & watcher=$!; wait $watcher; kill $stopper sh /usr/bin/git -c core.fsmonitor= '
        table = {10: self.TABLE[10], 90: (10, wrap + 'fsmonitor--daemon run'), 91: (10, wrap + 'push origin main'),
                 92: (10, "/bin/zsh -c eval 'git fsmonitor--daemon run' && pwd -P >| /tmp/cwd")}
        self.assertEqual([pid for pid, _ in handover.strays(10, table, 30)], [91, 92])


class DriverLineTests(unittest.TestCase):
    """The pass of 2026-11-15 (DECISIONS 135). The tranche before it booked
    fifty landings without a pass against a backstop of twenty, wrote
    "Twenty landings are booked today" at 12:16 and went on; its driver
    crossed 400 k at 13:10 and ended the day at 536 k without naming the
    line. Both rules were prose. These are what the gate and the brief ask."""

    def test_a_brief_is_refused_at_twenty_landings_since_the_pass(self):
        ok, line = handover.brief_line(19)
        self.assertTrue(ok)
        ok, line = handover.brief_line(20)
        self.assertFalse(ok)
        self.assertIn('20 landings since the last pass', line)
        self.assertIn("handover.py push <the gate's log> --then steer", line)

    def test_the_lanes_that_are_out_count_against_the_backstop(self):
        # Item 5686 was seated at 17 landings with three lanes live (2026-12-27).
        three = ['lane-5682', 'lane-5684', 'lane-5685']
        ok, line = handover.brief_line(17, live=three)
        self.assertFalse(ok)
        for word in ('17 landings since the last pass', '3 lanes out', 'lane-5682, lane-5684, lane-5685', 'is 20'):
            self.assertIn(word, line)
        self.assertTrue(handover.brief_line(16, live=three)[0])
        self.assertIn('1 lane out', handover.brief_line(19, live=['lane-1'])[1])
        self.assertTrue(handover.brief_line(17, waiver='a word of Ramon', live=three)[0])
        self.assertTrue(handover.brief_line(None, live=three)[0])

    def test_a_scoped_gate_is_refused_past_what_the_seats_held(self):
        ok, line = handover.landings_line(19, scoped=True)
        self.assertTrue(ok)
        self.assertNotIn('backstop reached', line)
        ok, line = handover.landings_line(25, scoped=True)   # twenty, and the five seats
        self.assertTrue(ok)
        self.assertIn('backstop reached', line)
        ok, line = handover.landings_line(26, scoped=True)
        self.assertFalse(ok)
        self.assertIn('26 landings since the last pass', line)
        # The way out is the drain's own gate: whole, then the handover.
        ok, line = handover.landings_line(50, scoped=False)
        self.assertTrue(ok)
        self.assertIn('backstop reached', line)

    def test_a_count_that_cannot_be_read_says_so_and_refuses_nothing(self):
        ok, line = handover.landings_line(None, scoped=True)
        self.assertTrue(ok)
        self.assertIn('not read', line)
        self.assertTrue(handover.brief_line(None)[0])

    def test_a_waiver_is_printed_with_its_reason(self):
        ok, line = handover.landings_line(31, scoped=True, waiver="Fable's week reads 91 %")
        self.assertTrue(ok)
        self.assertIn("waived: Fable's week reads 91 %", line)
        self.assertTrue(handover.brief_line(31, waiver="Fable's week reads 91 %")[0])

    def test_a_codex_branch_ahead_of_the_tree_refuses_a_brief_and_names_itself(self):
        # 2026-11-18: the driver woke at 06:07 with codex/live-game-recording 23
        # commits ahead of its HEAD, a pure fast-forward, spawned four lanes
        # and numbered three items Codex had already used (DECISIONS 142 §2).
        ok, line = handover.astra_line([('codex/live-game-recording', 23)])
        self.assertFalse(ok)
        self.assertIn('codex/live-game-recording', line)
        self.assertIn('23', line)
        self.assertTrue(handover.astra_line([])[0])
        ok, line = handover.astra_line([('codex/old', 4)], waiver='abandoned, Ramon 11-18')
        self.assertTrue(ok)

    # The driver seated a lane at 02:0x on 2026-12-22 with the week at 43 %
    # against a day's line of 42 and stopped it a minute later: the reading
    # before each spawn was prose (the pass of 2026-12-22).
    WEEK = {'windows': [
        {'kind': 'seven_day_fable', 'pct': 28, 'ts': '2026-12-22T06:50:00.000Z',
         'from': '2026-12-19T11:00:00.000Z', 'resetsAt': '2026-12-26T11:00:00.000Z', 'reset': None},
        {'kind': 'seven_day', 'pct': 43, 'ts': '2026-12-22T06:58:00.000Z',
         'from': '2026-12-19T11:00:00.000Z', 'resetsAt': '2026-12-26T11:00:00.000Z', 'reset': None}]}

    @staticmethod
    def at(text):
        import datetime
        return datetime.datetime.fromisoformat(text)

    def lore(self, answer, code=0, err=''):
        def run(argv, **kwargs):
            self.assertEqual(argv[:2], ['lore', 'limits'])
            return subprocess.CompletedProcess(argv, code, answer if isinstance(answer, str) else json.dumps(answer), err)
        return run

    def week(self, answer, now, waiver=None, **kwargs):
        return handover.week_line(handover.week_reading(run=self.lore(answer, **kwargs), now=self.at(now)), waiver)

    def test_a_week_past_the_day_s_line_refuses_a_brief_with_both_numbers(self):
        ok, line = self.week(self.WEEK, '2026-12-22T07:05:00+00:00')
        self.assertFalse(ok)
        self.assertIn('43 %', line)
        self.assertIn("day's line of 42", line)
        # 06:00 -05:00, the fourth day begins and the line is 56.
        ok, line = self.week(self.WEEK, '2026-12-22T11:00:00+00:00')
        self.assertTrue(ok, line)
        self.assertIn("day's line of 56", line)

    def test_a_week_at_the_line_is_refused_and_one_point_under_is_not(self):
        for pct, want in ((41, True), (42, False)):
            answer = json.loads(json.dumps(self.WEEK))
            answer['windows'][1]['pct'] = pct
            self.assertEqual(self.week(answer, '2026-12-22T07:05:00+00:00')[0], want, pct)

    def test_a_week_reset_on_demand_counts_its_days_from_that_reset(self):
        answer = json.loads(json.dumps(self.WEEK))
        answer['windows'][1].update(pct=15, reset={'at': '2026-12-22T01:00:00.000Z', 'pct': 0})
        ok, line = self.week(answer, '2026-12-22T07:05:00+00:00')
        self.assertFalse(ok)
        self.assertIn("day's line of 14", line)

    def test_a_week_that_cannot_be_read_refuses_and_says_so(self):
        # 09:20 on 2026-12-22: lore's database was locked.
        now = '2026-12-22T14:20:00+00:00'
        old = json.loads(json.dumps(self.WEEK))
        old['windows'][1]['resetsAt'] = '2026-12-19T11:00:00.000Z'
        cases = [self.week('', now, code=1, err='SQLiteError: database is locked'),
                 self.week('no json', now), self.week({'windows': []}, now), self.week({'windows': None}, now),
                 self.week([], now), self.week(old, now)]
        def gone(argv, **kwargs):
            raise FileNotFoundError('lore')
        def slow(argv, **kwargs):
            raise subprocess.TimeoutExpired(argv, 60)
        cases += [handover.week_line(handover.week_reading(run=r, now=self.at(now))) for r in (gone, slow)]
        for ok, line in cases:
            self.assertFalse(ok, line)
            self.assertIn('could not be read', line)
        self.assertIn('database is locked', cases[0][1])

    def test_the_week_s_override_passes_both_and_prints_its_reason(self):
        for answer, code in ((self.WEEK, 0), ('', 1)):
            ok, line = self.week(answer, '2026-12-22T07:05:00+00:00', waiver='the pass', code=code)
            self.assertTrue(ok)
            self.assertIn('overridden: the pass', line)

    def test_the_codex_branches_ahead_are_read_from_a_repository(self):
        with tempfile.TemporaryDirectory() as d:
            def git(*a):
                subprocess.run(['git', '-c', 'user.name=t', '-c', 'user.email=t@t', *a], cwd=d,
                               check=True, capture_output=True)
            git('init', '-q', '-b', 'main')
            git('commit', '-q', '--allow-empty', '-m', 'base')
            git('branch', 'codex/merged')
            git('checkout', '-q', '-b', 'codex/ahead')
            git('commit', '-q', '--allow-empty', '-m', 'one')
            git('commit', '-q', '--allow-empty', '-m', 'two')
            git('checkout', '-q', 'main')
            self.assertEqual(handover.astra_ahead(cwd=d), [('codex/ahead', 2)])
            git('merge', '-q', '--ff-only', 'codex/ahead')
            self.assertEqual(handover.astra_ahead(cwd=d), [])

    def test_the_driver_s_depth_warns_at_the_line_and_refuses_at_the_ceiling(self):
        ok, line = handover.depth_line(399_000)
        self.assertTrue(ok)
        self.assertNotIn('clear', line)
        ok, line = handover.depth_line(412_000)
        self.assertTrue(ok)
        self.assertIn('412 k', line)
        self.assertIn('bank on this gate and clear', line)
        ok, line = handover.depth_line(451_000)
        self.assertFalse(ok)
        self.assertIn('--ungated', line)
        ok, line = handover.depth_line(None)
        self.assertTrue(ok)
        self.assertIn('not read', line)

    def test_the_wake_s_opener_is_the_queue_s_own_paragraph(self):
        queue = ('## Where things stand\n*dated*\nScoreboard: x\n\n'
                 '**Opener: continue the tranche (`commander`, Opus 5.5)** — check the gate;\n'
                 'cut the seats.\n\n## The queue\n\n4159. An item.\n')
        self.assertEqual(handover.queue_opener(queue),
                         '**Opener: continue the tranche (`commander`, Opus 5.5)** — check the gate;\ncut the seats.')
        with self.assertRaises(ValueError):
            handover.queue_opener('## Where things stand\nno opener here\n')
        with self.assertRaises(ValueError):
            handover.queue_opener(queue + '\n**Opener: a second one**\n')

    def test_an_ungated_handover_tells_the_new_row_to_gate_first(self):
        text = handover.ungated_opener('abc123def', 'continue the tranche')
        self.assertTrue(text.startswith('The tip `abc123def` is committed and neither gated nor pushed'))
        self.assertIn('tools/gate_run.sh abc123def', text)
        self.assertTrue(text.endswith('continue the tranche'))


class TrunkTests(unittest.TestCase):
    def test_a_trunk_left_behind_the_pushed_tip_refuses_the_gate(self):
        # 2026-11-22: origin/main stood on gate-4532b's tip through seven
        # green gates, 137 commits behind the pushed branch at the drain
        # (DECISIONS 151 §3).
        ok, line = handover.trunk_line(137, 'worktree-replan-pdb')
        self.assertFalse(ok)
        self.assertIn('137', line)
        self.assertIn('git push origin worktree-replan-pdb:main', line)
        self.assertTrue(handover.trunk_line(0, 'worktree-replan-pdb')[0])
        ok, line = handover.trunk_line(None, 'worktree-replan-pdb')
        self.assertTrue(ok)
        self.assertIn('could not be read', line)

    def test_the_trunk_s_lag_is_read_from_a_repository(self):
        with tempfile.TemporaryDirectory() as d:
            origin, work = os.path.join(d, 'origin.git'), os.path.join(d, 'work')

            def git(*a, cwd=work):
                subprocess.run(['git', '-c', 'user.name=t', '-c', 'user.email=t@t', *a], cwd=cwd,
                               check=True, capture_output=True)
            subprocess.run(['git', 'init', '-q', '--bare', '-b', 'main', origin], check=True, capture_output=True)
            subprocess.run(['git', 'init', '-q', '-b', 'main', work], check=True, capture_output=True)
            git('remote', 'add', 'origin', origin)
            git('commit', '-q', '--allow-empty', '-m', 'base')
            git('push', '-q', 'origin', 'main')
            # Another branch's tree is not asked: Codex gates its own.
            self.assertEqual(handover.trunk_behind(cwd=work, integration='integration'), (None, 'main'))
            git('checkout', '-q', '-b', 'integration')
            git('commit', '-q', '--allow-empty', '-m', 'one')
            git('commit', '-q', '--allow-empty', '-m', 'two')
            git('push', '-q', 'origin', 'integration')
            self.assertEqual(handover.trunk_behind(cwd=work, integration='integration'), (2, 'integration'))
            # An unpushed commit is not the trunk's to hold: the count is
            # between the two refs on origin.
            git('commit', '-q', '--allow-empty', '-m', 'three')
            self.assertEqual(handover.trunk_behind(cwd=work, integration='integration'), (2, 'integration'))
            git('push', '-q', 'origin', 'integration~1:main')
            self.assertEqual(handover.trunk_behind(cwd=work, integration='integration'), (0, 'integration'))


class PushTests(unittest.TestCase):
    """The pass of 2026-12-06, second: a booking went to origin a minute
    before its gate opened, and `origin/main` stood red for seven."""

    def repo(self, d):
        origin, work = os.path.join(d, 'origin.git'), os.path.join(d, 'work')

        def git(*a, cwd=work):
            return subprocess.run(['git', '-c', 'user.name=t', '-c', 'user.email=t@t', *a], cwd=cwd,
                                  check=True, capture_output=True, text=True).stdout.strip()
        subprocess.run(['git', 'init', '-q', '--bare', '-b', 'main', origin], check=True, capture_output=True)
        subprocess.run(['git', 'init', '-q', '-b', 'main', work], check=True, capture_output=True)
        git('remote', 'add', 'origin', origin)
        git('commit', '-q', '--allow-empty', '-m', 'the last gated tip')
        git('push', '-q', 'origin', 'main')
        git('checkout', '-q', '-b', 'integration')
        git('push', '-q', 'origin', 'integration')
        git('commit', '-q', '--allow-empty', '-m', 'a booking')
        return work, git

    def log(self, d, name, sha, last='gate exit 0', steps='9 of 9 ran (pins, release)', lane=False,
            unsaid=False):
        path = os.path.join(d, name)
        with open(path, 'w') as f:
            f.write(f'Gate tree: /gate at {sha}\nGate start: 1 x\nGate pid: 7\n'
                    + ('Lane suite: 3 filters\n' if lane else '' if unsaid else
                       'Booking gate whole: every test and every held-out game, cold and dense\n')
                    + f'Gate steps: {steps}\n{last}\n')
        return path

    def test_a_green_log_s_commit_goes_to_both_refs_and_head_past_it_stays(self):
        with tempfile.TemporaryDirectory() as d:
            work, git = self.repo(d)
            gated = git('rev-parse', 'HEAD')
            git('commit', '-q', '--allow-empty', '-m', 'a merge made while the gate ran')
            code, lines = handover.push_gated(self.log(d, 'gate-book-a.log', gated), cwd=work,
                                              integration='integration')
            self.assertEqual(code, 0, lines)
            self.assertEqual(git('rev-parse', 'origin/integration'), gated)
            self.assertEqual(git('rev-parse', 'origin/main'), gated)
            self.assertIn('gate-book-a gated green', lines[0])
            self.assertIn('1 commit(s) past it', lines[1])

    def test_a_push_prunes_the_lanes_the_trunk_holds_and_no_other_branch(self):
        """DECISIONS 187 §3: a merged lane's branch goes at the push; one
        whose commits the trunk lacks, one under a worktree and Astra's stay."""
        with tempfile.TemporaryDirectory() as d:
            work, git = self.repo(d)
            base = git('rev-parse', 'origin/main')
            for name in ('worktree-att-1', 'worktree-att-3', 'codex/merged'):
                git('push', '-q', 'origin', f'{base}:refs/heads/{name}')
            git('worktree', 'add', '-q', '-b', 'worktree-att-3', os.path.join(d, 'lane3'), base)
            git('checkout', '-q', '-b', 'worktree-att-2')
            git('commit', '-q', '--allow-empty', '-m', 'a landing the trunk does not hold')
            git('push', '-q', 'origin', 'worktree-att-2')
            git('checkout', '-q', 'integration')
            code, _ = handover.push_gated(self.log(d, 'gate-book-a.log', git('rev-parse', 'HEAD')), cwd=work,
                                          integration='integration')
            self.assertEqual(code, 0)
            line = handover.pruned_line(cwd=work)
            self.assertIn('1 merged lane branch(es) deleted', line)
            self.assertIn('1 stand under a worktree', line)
            self.assertIn('left for a person: worktree-att-2', line)
            left = git('for-each-ref', '--format=%(refname:strip=3)', 'refs/remotes/origin').split()
            self.assertNotIn('worktree-att-1', left)
            for name in ('worktree-att-2', 'worktree-att-3', 'codex/merged', 'main', 'integration'):
                self.assertIn(name, left)

    def test_a_red_log_a_lane_s_and_one_in_flight_push_nothing(self):
        with tempfile.TemporaryDirectory() as d:
            work, git = self.repo(d)
            base, head = git('rev-parse', 'origin/main'), git('rev-parse', 'HEAD')
            for name, kw, word in (
                    ('gate-red.log', dict(last='gate exit 1'), 'does not end `gate exit 0`'),
                    ('gate-not-reached.log', dict(steps='6 of 9 ran (pins); not reached: release'),
                     'green receipt'),
                    ('gate-in-flight.log', dict(last='test result: ok'), 'does not end `gate exit 0`'),
                    ('gate-lane.log', dict(lane=True), "a lane's gate"),
                    ('gate-unsaid.log', dict(unsaid=True), 'says no scope of its own')):
                code, lines = handover.push_gated(self.log(d, name, head, **kw), cwd=work,
                                                  integration='integration')
                self.assertEqual(code, 1, name)
                self.assertIn('nothing pushed', lines[0])
                self.assertIn(word, lines[0], name)
                self.assertEqual(git('rev-parse', 'origin/integration'), base, name)
                self.assertEqual(git('rev-parse', 'origin/main'), base, name)

    def test_a_commit_off_head_s_line_and_another_tree_are_refused(self):
        with tempfile.TemporaryDirectory() as d:
            work, git = self.repo(d)
            code, lines = handover.push_gated(self.log(d, 'gate-other.log', 'a' * 40), cwd=work,
                                              integration='integration')
            self.assertEqual(code, 1)
            self.assertIn("not on HEAD's line", lines[0])
            code, lines = handover.push_gated(self.log(d, 'gate-x.log', git('rev-parse', 'HEAD')), cwd=work,
                                              integration='elsewhere')
            self.assertEqual(code, 2)
            code, lines = handover.push_gated(os.path.join(d, 'gate-none.log'), cwd=work, integration='integration')
            self.assertEqual(code, 1)

    def test_the_pushed_line_names_a_tip_no_green_gate_ran_on(self):
        with tempfile.TemporaryDirectory() as d:
            sha, other = 'b' * 40, 'c' * 40
            self.log(d, 'gate-book-a.log', sha)
            self.log(d, 'gate-book-b.log', other, last='gate exit 1')
            self.log(d, 'gate-book-c.log', 'd' * 40, unsaid=True)
            greens = handover.green_commits(d)
            self.assertEqual(greens, {sha})
            self.assertIn('is a gated tip', handover.pushed_line(sha, greens, 'integration'))
            line = handover.pushed_line(other, greens, 'integration')
            self.assertIn('no green gate here ran on it', line)
            self.assertIn('handover.py push', line)
            self.assertIn('could not be read', handover.pushed_line(sha, handover.green_commits(d + '/none'), 'x'))


class LaneReapTests(unittest.TestCase):
    """The tranche of 2026-12-19: three lanes' trees were reaped before their
    booking gates had exited (items 5400, 5407, 5422), and two of those gates
    went red. The chain's last act was prose."""

    def lane(self, branch, name='lane-5400', ref='aaaa0001'):
        return {'archived': False, 'job': {'tempo': 'idle'}, 'worktree': {'branch': branch},
                'session': {'name': name, 'id': ref, 'state': 'done', 'cwd': '/x', 'pid': 1}}

    def merged(self, d):
        work, git = PushTests.repo(self, d)
        git('checkout', '-q', '-b', 'worktree-att-5400')
        git('commit', '-q', '--allow-empty', '-m', 'the lane')
        git('checkout', '-q', 'integration')
        git('merge', '-q', '--no-ff', 'worktree-att-5400', '-m', 'Merge worktree-att-5400')
        return work, git

    def test_a_lane_whose_merge_a_green_gate_ran_on_may_be_reaped(self):
        with tempfile.TemporaryDirectory() as d:
            work, git = self.merged(d)
            log = PushTests.log(self, d, 'gate-book.log', git('rev-parse', 'HEAD'))
            ok, line = handover.lane_gated(self.lane('worktree-att-5400'), log, cwd=work)
            self.assertTrue(ok, line)
            self.assertIn('gate-book gated green', line)

    def test_a_gate_in_flight_or_red_keeps_the_lane(self):
        with tempfile.TemporaryDirectory() as d:
            work, git = self.merged(d)
            head = git('rev-parse', 'HEAD')
            for name, last, word in (('gate-in-flight.log', 'test result: ok', 'does not end `gate exit 0`'),
                                     ('gate-red.log', 'gate exit 1', 'does not end `gate exit 0`')):
                log = PushTests.log(self, d, name, head, last=last)
                ok, line = handover.lane_gated(self.lane('worktree-att-5400'), log, cwd=work)
                self.assertFalse(ok, name)
                self.assertIn('not reaped', line)
                self.assertIn(word, line, name)

    def test_a_gate_that_ran_before_the_lane_s_merge_keeps_the_lane(self):
        with tempfile.TemporaryDirectory() as d:
            work, git = self.merged(d)
            log = PushTests.log(self, d, 'gate-before.log', git('rev-parse', 'origin/main'))
            ok, line = handover.lane_gated(self.lane('worktree-att-5400'), log, cwd=work)
            self.assertFalse(ok)
            self.assertIn('does not hold', line)

    def test_a_driver_row_and_a_row_with_no_branch_are_refused(self):
        with tempfile.TemporaryDirectory() as d:
            work, git = self.merged(d)
            log = PushTests.log(self, d, 'gate-book.log', git('rev-parse', 'HEAD'))
            ok, line = handover.lane_gated(self.lane('integration', name='commander'), log, cwd=work)
            self.assertFalse(ok)
            self.assertIn('handover.py reap', line)
            ok, line = handover.lane_gated(self.lane('worktree-att-9999'), log, cwd=work)
            self.assertFalse(ok)
            self.assertIn('no branch', line)


class SpawnTests(unittest.TestCase):
    def test_a_handover_to_the_row_s_own_name_says_it_means_the_duplicate(self):
        # The wake of 2026-11-16 was armed and fired at 06:07, and
        # `handover.py wake` exited 1: the row the cron fired into was
        # `commander`, the row it spawns is `commander`, and ccc 0.1.50
        # refuses a `--name` a live job in that folder already answers to
        # ("'commander' is already working as 0cc9a398 in that same folder
        # … --replace … or --allow-duplicate to mean it"). The pass of
        # 2026-11-16 reproduced it with a throwaway row (exit 1, the same
        # sentence) and passed with the flag. `--replace` would stop the
        # caller under its own spawn; the new row reaps the old by its ref.
        argv = handover.spawn_argv('commander', TREE, own_name='commander')
        self.assertIn('--allow-duplicate', argv)
        self.assertNotIn('--replace', argv)
        self.assertEqual(argv[-1], '-')

    def test_a_handover_to_the_other_row_asks_for_no_duplicate(self):
        # steer → commander and commander → steer: a same-named row still
        # standing there is one the reap missed, and ccc's refusal is right.
        for name, own in (('commander', 'steer'), ('steer', 'commander'), ('commander', None)):
            argv = handover.spawn_argv(name, TREE, own_name=own)
            self.assertNotIn('--allow-duplicate', argv)
            model, effort = handover.DRIVERS[name]
            self.assertEqual(argv[:10], ['ccc', 'spawn', '--name', name, '--cwd', TREE, '--model', model,
                                         '--effort', effort])


class PathTests(unittest.TestCase):
    def test_the_tool_finds_ccc_and_lore_from_a_bare_shell(self):
        # A cron's wake runs `handover.py wake` in a row's shell as it
        # stands, and a driver row's Bash has no Homebrew or bun on its PATH
        # until a call exports them: from `env -i`, `check` died on
        # `FileNotFoundError: 'ccc'` (the pass of 2026-11-15). The tool adds
        # the directories itself, once, ahead of what is there.
        path = handover.tool_path('/usr/bin:/bin', '/Users/x')
        self.assertEqual(path, '/opt/homebrew/bin:/Users/x/.local/bin:/Users/x/.bun/bin:/Users/x/.cargo/bin:/usr/bin:/bin')
        self.assertEqual(handover.tool_path(path, '/Users/x'), path)


class PushThenTests(unittest.TestCase):
    """The pass of 2026-12-21, third: the driver fd6f00ab pushed its drain,
    wrote "I'm handing over to the pass now" and ended its turn with no
    `to`; the loop stood a hundred minutes. These run `main` on a repository
    made here with every call to the host answered by `host`: no ccc, no
    row, no watcher."""

    ME = 'aaaa0001'

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = os.path.realpath(tmp.name)
        origin, self.work = os.path.join(self.dir, 'origin.git'), os.path.join(self.dir, 'work')
        subprocess.run(['git', 'init', '-q', '--bare', '-b', 'main', origin], check=True, capture_output=True)
        subprocess.run(['git', 'init', '-q', '-b', 'main', self.work], check=True, capture_output=True)
        self.git('remote', 'add', 'origin', origin)
        self.commit('docs/audit/2026-01-01-fable-pass-first.md')
        self.git('push', '-q', 'origin', 'main')
        self.git('checkout', '-q', '-b', handover.INTEGRATION)
        self.git('push', '-q', 'origin', handover.INTEGRATION)
        self.opener = os.path.join(self.dir, 'opener.md')
        Path(self.opener).write_text('The opener of the other row.')
        self.me, self.lanes, self.spawned, self.children, self.landed = 'commander', [], [], '', 0
        cwd = os.getcwd()
        self.addCleanup(os.chdir, cwd)
        os.chdir(self.work)
        env = {'CLAUDE_JOB_DIR': f'/jobs/{self.ME}'}
        for patch in (mock.patch.object(handover, 'run', self.host), mock.patch.dict(os.environ, env)):
            patch.start()
            self.addCleanup(patch.stop)
        os.environ.pop(handover.WAIVER, None)

    def git(self, *a):
        return subprocess.run(['git', '-c', 'user.name=t', '-c', 'user.email=t@t', *a], cwd=self.work,
                              check=True, capture_output=True, text=True).stdout.strip()

    def host(self, argv, stdin=None):
        """`handover.run`, with git real and everything else authored."""
        if argv[0] == 'git':
            return subprocess.run(argv, capture_output=True, text=True)
        answer = None
        if argv[:2] == ['ccc', 'list']:
            answer = json.dumps([row(self.me, self.ME, 'working', cwd=self.work)] + self.lanes)
        elif argv[:2] == ['ccc', 'spawn']:
            self.spawned.append((argv[argv.index('--name') + 1], stdin))
            answer = json.dumps({'ref': 'bbbb0002'})
        elif argv[0] == 'ps':
            answer = self.children
        elif argv[1:] and argv[1].endswith('driver_watch.py') and argv[2:] == ['start', 'bbbb0002']:
            answer = 'watching'
        if answer is None:
            raise AssertionError(f'a call to the host these tests do not answer: {argv}')
        return subprocess.CompletedProcess(argv, 0, answer, '')

    def commit(self, path, text='x'):
        full = Path(self.work) / path
        full.parent.mkdir(parents=True, exist_ok=True)
        full.write_text(text)
        self.git('add', path)
        self.git('commit', '-q', '-m', f'write {path}')

    def land(self, n):
        for _ in range(n):
            self.landed += 1
            self.commit(f'docs/journal/2026-01-01-item-{self.landed}.md')

    def queue(self, name):
        self.commit('docs/QUEUE.md', f'# Queue\n\n**Opener: the next (`{name}`), off the last (`other` x).** Act.\n\nEnd.\n')

    def log(self, scoped=False, last='gate exit 0'):
        path = os.path.join(self.dir, 'gate-drain.log')
        Path(path).write_text(
            f"Gate tree: /gate at {self.git('rev-parse', 'HEAD')}\nGate start: 1 x\nGate pid: 7\n"
            + ('Booking gate scoped to abc (tier 1): 9 closed held-out score tests left\n' if scoped else
               'Booking gate whole: every test and every held-out game, cold and dense\n')
            + f'Gate steps: 9 of 9 ran (pins, release)\n{last}\n')
        return path

    def push(self, log, *then):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            try:
                code = handover.main(['push', log, *then])
            except SystemExit as e:
                code = e.code
        return code, out.getvalue()

    def then(self, name):
        return '--then', name, '--opener-file', self.opener

    def assertPushed(self):
        for ref in ('main', handover.INTEGRATION):
            self.assertEqual(self.git('ls-remote', 'origin', f'refs/heads/{ref}').split()[0],
                             self.git('rev-parse', 'HEAD'))

    def test_a_drain_s_push_spawns_the_pass_in_the_same_command(self):
        self.land(20)
        code, out = self.push(self.log(), *self.then('steer'))
        self.assertEqual(code, 0, out)
        self.assertPushed()
        self.assertEqual([name for name, _ in self.spawned], ['steer'])
        self.assertIn(f'handover.py reap {self.ME}', self.spawned[0][1])
        self.assertIn('The opener of the other row.', self.spawned[0][1])

    def test_a_pass_s_push_spawns_the_commander_the_same_way(self):
        self.me = 'steer'
        self.queue('commander')
        code, out = self.push(self.log(), *self.then('commander'))
        self.assertEqual(code, 0, out)
        self.assertPushed()
        self.assertEqual([name for name, _ in self.spawned], ['commander'])

    def test_a_whole_gate_at_the_backstop_with_no_then_pushes_and_names_the_command(self):
        self.land(20)
        log = self.log()
        code, out = self.push(log)
        self.assertEqual(code, handover.OWED, out)
        self.assertPushed()
        self.assertEqual(self.spawned, [])
        self.assertIn('20 landings since the last pass', out)
        self.assertIn(f'python3 tools/handover.py push {log} --then steer --opener-file <file>', out)
        # The command it names is one that runs: the push again is a no-op.
        code, out = self.push(log, *self.then('steer'))
        self.assertEqual(code, 0, out)
        self.assertEqual([name for name, _ in self.spawned], ['steer'])

    def test_a_push_mid_tranche_and_a_scoped_one_owe_nothing(self):
        self.queue('commander')
        self.land(19)
        self.assertEqual(self.push(self.log())[0], 0)              # whole, under the backstop
        self.queue('steer')
        self.assertEqual(self.push(self.log(scoped=True))[0], 0)   # scoped, whatever the opener names
        self.land(21)
        self.assertEqual(self.push(self.log(scoped=True))[0], 0)   # the drain's bookings, before its whole gate
        self.assertPushed()
        self.assertEqual(self.spawned, [])

    def test_the_queue_s_opener_naming_the_other_row_owes_it_under_the_backstop(self):
        self.land(3)
        self.queue('steer')
        code, out = self.push(self.log())
        self.assertEqual(code, handover.OWED, out)
        self.assertIn("the queue's opener is `steer`'s", out)
        self.assertIn('--then steer', out)
        self.me = 'steer'                                          # the pass, opening on that same queue
        self.assertEqual(self.push(self.log())[0], 0)
        self.queue('commander')                                    # and handing back
        code, out = self.push(self.log())
        self.assertEqual(code, handover.OWED, out)
        self.assertIn('--then commander', out)

    def test_a_lane_still_out_keeps_the_opener_from_owing(self):
        self.queue('steer')
        self.git('branch', 'worktree-att-9')
        lane = row('lane-9', 'cccc0003', cwd='/lane')
        lane['worktree'] = {'branch': 'worktree-att-9'}
        self.lanes = [lane]
        self.assertEqual(self.push(self.log())[0], handover.OWED)   # merged, its row not yet reaped
        lane['job']['tempo'] = 'active'
        self.assertEqual(self.push(self.log())[0], 0)
        lane['job']['tempo'] = 'idle'
        self.git('checkout', '-q', 'worktree-att-9')
        self.commit('work.txt')
        self.git('checkout', '-q', handover.INTEGRATION)
        self.assertEqual(self.push(self.log())[0], 0)

    def test_a_pass_past_the_backstop_and_a_waived_one_are_not_sent_to_the_pass(self):
        self.land(20)
        with mock.patch.dict(os.environ, {handover.WAIVER: "Fable's week reads 91 %"}):
            self.assertEqual(self.push(self.log())[0], 0)
        self.me = 'steer'       # its record is not written yet
        self.assertEqual(self.push(self.log())[0], 0)

    def refused(self, word, *then):
        code, out = self.push(self.log(), *(then or self.then('steer')))
        self.assertEqual(code, handover.OWED, out)
        self.assertIn(word, out)
        self.assertIn('the push above stands', out)
        self.assertLess(out.index('Pushed:'), out.index(word))
        self.assertIn('--then steer --opener-file', out)
        self.assertEqual(self.spawned, [])

    def test_what_to_refuses_is_refused_after_the_push_and_the_push_is_said(self):
        Path(self.work, 'stray.txt').write_text('x')
        self.refused('the tree is dirty')
        self.assertPushed()
        os.remove(os.path.join(self.work, 'stray.txt'))
        self.children = '  40     1 /bin/zsh -c zsh tools/gate_run.sh abc gate.log\n'
        self.refused('a command is still running under this row')
        self.children = ''
        self.refused('opener', '--then', 'steer', '--opener-file', os.path.join(self.dir, 'none.md'))
        log = self.log()
        self.commit('late.txt')
        code, out = self.push(log, *self.then('steer'))
        self.assertEqual(code, handover.OWED, out)
        self.assertIn('push the gated tip first', out)

    def test_a_missing_opener_is_refused_before_another_row_is_reaped(self):
        self.lanes = [row('steer', 'dddd0004', cwd=self.work)]     # a reap of it would call the host
        self.refused('opener', '--then', 'steer', '--opener-file', os.path.join(self.dir, 'none.md'))

    def test_a_red_gate_pushes_nothing_and_hands_nothing_over(self):
        self.land(20)
        code, out = self.push(self.log(last='gate exit 1'), *self.then('steer'))
        self.assertEqual(code, 1)
        self.assertIn('nothing pushed', out)
        self.assertIn('no handover', out)
        self.assertEqual(self.spawned, [])

    def test_one_flag_without_the_other_pushes_nothing(self):
        before = self.git('rev-parse', 'origin/main')
        self.land(1)
        for flags in (('--then', 'steer'), ('--opener-file', self.opener)):
            self.assertEqual(self.push(self.log(), *flags)[0], 2)
        self.assertEqual(self.git('ls-remote', 'origin', 'refs/heads/main').split()[0], before)


class LandingsTests(unittest.TestCase):
    """The count's zero is the commit that added the newest pass record, and
    a landing is an item whose journal was added after it: on a repository
    made here."""

    def git(self, *argv):
        out = subprocess.run(['git', *argv], cwd=self.dir, capture_output=True, text=True,
                             env={**os.environ, 'GIT_AUTHOR_NAME': 't', 'GIT_AUTHOR_EMAIL': 't@t',
                                  'GIT_COMMITTER_NAME': 't', 'GIT_COMMITTER_EMAIL': 't@t'})
        self.assertEqual(out.returncode, 0, out.stderr)
        return out.stdout.strip()

    def commit(self, path, text='x'):
        full = Path(self.dir) / path
        full.parent.mkdir(parents=True, exist_ok=True)
        full.write_text(text)
        self.git('add', path)
        self.git('commit', '-q', '-m', f'write {path}')

    def land(self, n, ff=False):
        self.git('checkout', '-q', '-b', f'lane-{n}')
        self.commit(f'work-{n}.txt')
        self.commit(f'docs/journal/2026-01-01-item-{n}.md')
        if ff:
            # The lane takes the trunk into itself and the driver's merge is
            # then a fast-forward: the first parent is the lane's commit.
            self.git('merge', '-q', '--no-ff', '-m', f'Merge trunk into lane-{n}', 'trunk')
        self.git('checkout', '-q', 'trunk')
        self.git('merge', '-q', *([] if ff else ['--no-ff', '-m', f'Merge lane-{n}']), f'lane-{n}')

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = self.tmp.name
        self.git('init', '-q', '-b', 'trunk')
        self.commit('README.md')

    def tearDown(self):
        self.tmp.cleanup()

    def test_no_pass_record_is_no_count(self):
        self.land(1)
        self.assertEqual(handover.landings_since_pass(self.dir), (None, None))

    def test_a_lane_is_live_until_its_item_s_journal_is_in_the_tree(self):
        self.commit('docs/audit/2026-01-01-fable-pass-first.md')
        self.land(1001)

        def row(name, **more):
            return {'session': {'name': name}, 'archived': False, **more}
        rows = [row('lane-1001', job={'tempo': 'active'}),  # merged, its goodbye still running: a landing, once
                row('lane-1002', job={'tempo': 'active'}), row('lane-1003', job={'tempo': 'idle'}),
                row('lane-1004'), row('lane-1005'), row('commander'), row('lane-notes'), {}]
        rows[3]['archived'] = True
        self.assertEqual(handover.lanes_live(rows, cwd=self.dir), ['lane-1002', 'lane-1003', 'lane-1005'])
        # The item a brief is written for is its own seat, spawned again or not.
        self.assertEqual(handover.lanes_live(rows, item=1003, cwd=self.dir), ['lane-1002', 'lane-1005'])

    def test_landings_are_the_items_journalled_since_the_record_was_added(self):
        self.land(1)
        self.commit('docs/audit/2026-01-01-fable-pass-first.md')
        self.land(2)
        self.land(3)
        self.commit('docs/audit/2026-01-01-fable-pass-first.md', 'amended: not a new pass')
        count, sha = handover.landings_since_pass(self.dir)
        self.assertEqual(count, 2)
        self.commit('docs/audit/2026-01-02-fable-pass-second.md')
        self.assertEqual(handover.landings_since_pass(self.dir)[0], 0)
        self.land(4)
        self.assertEqual(handover.landings_since_pass(self.dir)[0], 1)
        # A gate is asked about the commit it gates, not the caller's HEAD.
        self.assertEqual(handover.landings_since_pass(self.dir, tip='HEAD~1')[0], 0)

    def test_a_lane_merged_as_a_fast_forward_hides_no_landing(self):
        # The tranche of 2026-12-10: items 5171 and 5173 each took the trunk
        # into its branch and were merged as fast-forwards, so the first
        # parents ran down the lanes, the count read 17 where 23 had landed,
        # and the backstop of twenty was passed unheard.
        self.commit('docs/audit/2026-01-01-fable-pass-first.md')
        self.land(1)
        self.git('checkout', '-q', '-b', 'lane-3')
        self.commit('work-3.txt')
        self.commit('docs/journal/2026-01-01-item-3.md')
        self.git('checkout', '-q', 'trunk')
        self.land(2)
        self.git('checkout', '-q', 'lane-3')
        self.git('merge', '-q', '--no-ff', '-m', 'Merge trunk into lane-3', 'trunk')
        self.git('checkout', '-q', 'trunk')
        self.git('merge', '-q', 'lane-3')
        self.assertEqual(handover.landings_since_pass(self.dir)[0], 3)
        # A second journal for one item is one landing.
        self.commit('docs/journal/2026-01-02-item-3.md')
        self.assertEqual(handover.landings_since_pass(self.dir)[0], 3)



class AReapWhoseRowCameBack(unittest.TestCase):
    """The reap of 4d1447b1 (2026-12-22): `ccc stop` answered 0, the daemon
    had the row back idle on a new pid within seconds, `forget` refused, and
    a second run by hand removed it. A host of its own, on a clock that only
    `sleep` moves."""

    REF = 'eeee0005'

    def setUp(self):
        self.calls, self.now, self.slept = [], 0.0, []
        self.stop_code, self.backs = 0, 1   # `backs`: the stops the daemon undoes
        self.rows = [row('commander', self.REF, 'working')]
        for target, fake in (('run', self.run_host), ('roster', lambda fresh=False: self.rows)):
            p = mock.patch.object(handover, target, fake)
            p.start()
            self.addCleanup(p.stop)

    def time(self):
        return self.now

    def sleep(self, s):
        self.slept.append(s)
        self.now += s

    def run_host(self, argv, stdin=None):
        verb, code = argv[1] if argv[0] == 'ccc' else 'watch', 0
        self.calls.append(verb)
        if verb == 'stop':
            code = self.stop_code
            if code == 0 and self.calls.count('stop') > self.backs:
                self.rows[0]['session']['state'] = 'stopped'
        elif verb == 'forget':
            code = 0 if self.rows[0]['session']['state'] == 'stopped' else 1
            self.rows = self.rows if code else []
        return subprocess.CompletedProcess(argv, code, '{}', '')

    def reap(self):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = handover.reap(self.REF, clock=self)
        return code, out.getvalue() + err.getvalue()

    def test_a_row_the_daemon_brought_back_is_stopped_once_more(self):
        code, said = self.reap()
        self.assertEqual((code, self.calls), (0, ['watch', 'stop', 'forget', 'stop', 'forget']), said)
        self.assertIn(handover.REAP_RETRY_S, self.slept)
        self.assertIn('is back after a stop that answered 0', said)

    def test_never_more_than_one_retry(self):
        self.backs = 9
        code, said = self.reap()
        self.assertEqual((code, self.calls.count('stop'), self.calls.count('forget')), (1, 2, 2))
        self.assertIn('still has a process after stop and forget', said)

    def test_a_stop_that_failed_is_not_retried_and_one_that_held_needs_none(self):
        self.stop_code = 1
        self.assertEqual((self.reap()[0], self.calls), (1, ['watch', 'stop', 'forget']))
        self.stop_code, self.backs, self.calls = 0, 0, []
        self.assertEqual((self.reap()[0], self.calls), (0, ['watch', 'stop', 'forget']))
        self.assertNotIn(handover.REAP_RETRY_S, self.slept)


if __name__ == '__main__':
    unittest.main()
