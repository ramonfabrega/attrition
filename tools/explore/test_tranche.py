"""`tools/tranche.py`: a tranche's workers folded from `lore trace` (the
twenty-first pass, 2026-09-30).

The nineteenth pass measured a landing's wall clock by hand, the twentieth
by a scratch script, the twenty-first is the third reach. The fixture is
one worker's shape: a turn that backgrounds a gate and ends, the gap, the
re-invocation that reads the log — the gap is waiting, and its class is the
gate, not the `tail` that came last.
"""
import json
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import tranche  # noqa: E402


def req(ts, out=100, cache=200_000, usd=0.5):
    return {'requestId': ts, 'ts': ts, 'model': 'claude-opus-5-5', 'stopReason': 'end_turn',
            'input': 2, 'cacheWrite': 1_000, 'cacheRead': cache, 'output': out, 'thinking': 0,
            'listUsd': usd}


def ins(ts, command, request):
    return {'tool': 'Bash', 'input': '{"command":"%s"}' % command, 'ts': ts, 'ms': 1000,
            'error': False, 'result': '', 'requestId': request}


TRACE = {'transactions': [
    {'ts': '2026-09-30T10:00:00.000Z',
     'requests': [req('2026-09-30T10:00:00.000Z'), req('2026-09-30T10:00:30.000Z', cache=310_000, usd=1.0)],
     'instructions': [ins('2026-09-30T10:00:01.000Z', 'python3 tools/release_gate.py game --lane > g.log',
                          '2026-09-30T10:00:00.000Z'),
                      ins('2026-09-30T10:00:31.000Z', 'git log --oneline -1', '2026-09-30T10:00:30.000Z')]},
    {'ts': '2026-09-30T10:12:00.000Z',
     'requests': [req('2026-09-30T10:12:00.000Z'), req('2026-09-30T10:12:20.000Z')],
     'instructions': [ins('2026-09-30T10:12:01.000Z', 'tail -1 g.log', '2026-09-30T10:12:00.000Z')]},
]}


class Fold(unittest.TestCase):
    def test_a_gap_is_waiting_and_its_class_is_what_was_backgrounded(self):
        row = tranche.fold(TRACE, gap_s=90, deep_k=300)
        self.assertEqual(row['requests'], 4)
        self.assertEqual(row['price'], 2.5)
        self.assertEqual(row['peak_k'], 311)
        self.assertEqual(row['deep_share'], 0.4)
        self.assertEqual(row['clock_min'], 12.3)
        self.assertEqual(row['waiting_min'], 11.5)
        self.assertEqual(row['on'], {'gate': 11.5})

    def test_a_short_gap_is_working(self):
        row = tranche.fold(TRACE, gap_s=800, deep_k=300)
        self.assertEqual(row['waiting_min'], 0.0)
        self.assertEqual(row['on'], {})

    def test_the_classes(self):
        for command, cls in [('python3 tools/release_gate.py x --lane', 'gate'),
                             # The forty-first pass: the read of a gate's log after the
                             # wake is the gate's wait, not `other`.
                             ('tail -c 1200 /Users/x/.claude/jobs/a40adc8e/tmp/gate2.log; grep -E Lane x', 'gate'),
                             ('grep -aE \\"Lane verdict|^Gate steps\\" $CLAUDE_JOB_DIR/tmp/gate.log | tail -5', 'gate'),
                             ('zsh tools/gamelog/waitrun.sh /tmp/ron-runs/viadriver-1.log', 'capture'),
                             ('cat $J/tmp/chain1221.log | tail -5', 'capture'),
                             ('zsh tools/memcap.sh 16 cargo test --release', 'suite'),
                             ('uv run tools/emu/callfn.py', 'emulator'),
                             ('sed -n 1,5p docs/AI.md', 'other')]:
            self.assertEqual(tranche.classify({'input': '{"command":"%s"}' % command}), cls, command)
        self.assertEqual(tranche.classify({'input': '{"to":"attrition","message":"1291 status"}'}), 'status')
        self.assertEqual(tranche.classify(None), 'other')

    def test_the_classes_the_twenty_fifth_pass_asked_for(self):
        # Parked 1421: a gate run through a script in the job's tmp, and a
        # fanned batch's subagents, folded into `other` — 86 of 1477's 176
        # minutes, 56 of 1619's 63.
        self.assertEqual(tranche.classify({'input': '{"command":"zsh $CLAUDE_JOB_DIR/tmp/gate.sh"}'}), 'script')
        self.assertEqual(tranche.classify(
            {'input': '{"command":"python3 /Users/x/.claude/jobs/abc/tmp/probe.py 3395"}'}), 'script')
        self.assertEqual(tranche.classify({'tool': 'Agent', 'input': '{"prompt":"Sweep find_angle"}'}),
                         'subagent')

    def test_a_gap_that_ends_at_an_inbound_message_is_waiting_on_it(self):
        # Parked 1421's second class: 1398 waited 334 minutes for a
        # commander's reply and the gap read as the suite.
        trace = {'transactions': [
            {'ts': '2026-09-30T10:00:00.000Z', 'kind': 'prompt',
             'requests': [req('2026-09-30T10:00:00.000Z')],
             'instructions': [ins('2026-09-30T10:00:01.000Z', 'cargo test --release -p rondata x',
                                  '2026-09-30T10:00:00.000Z')]},
            {'ts': '2026-09-30T12:00:00.000Z', 'kind': 'relay',
             'requests': [req('2026-09-30T12:00:00.000Z')],
             'instructions': []},
        ]}
        row = tranche.fold(trace, gap_s=90, deep_k=300)
        self.assertEqual(row['on'], {'message': 120.0})

    def test_a_gap_after_an_agent_call_is_the_subagent_s_even_when_its_answer_arrives_as_a_relay(self):
        # The forty-third pass: a sweep lane's subagent answers as a relay
        # turn, and 3239's 85 minutes on five subagents read as `message`
        # (the shape lanes' message class 1.8 -> 13.3 minutes a session).
        trace = {'transactions': [
            {'ts': '2026-10-18T10:00:00.000Z', 'kind': 'prompt',
             'requests': [req('2026-10-18T10:00:00.000Z')],
             'instructions': [{'ts': '2026-10-18T10:00:01.000Z', 'tool': 'Agent',
                               'input': '{"description":"Sweep Unit::find_goody_box","subagent_type":"lean"}',
                               'turn': '2026-10-18T10:00:00.000Z'}]},
            {'ts': '2026-10-18T10:30:00.000Z', 'kind': 'relay',
             'requests': [req('2026-10-18T10:30:00.000Z')],
             'instructions': []},
        ]}
        row = tranche.fold(trace, gap_s=90, deep_k=300)
        self.assertEqual(row['on'], {'subagent': 30.0})



def bg(ts, command, request, task):
    """A Bash call the harness backgrounded: its result names the task id."""
    return {'tool': 'Bash', 'input': json.dumps({'command': command, 'run_in_background': True}), 'ts': ts,
            'ms': 50, 'error': False, 'requestId': request,
            'result': 'Command running in background with ID: %s. Output is being written to: '
                      '/private/tmp/claude-501/x/s/tasks/%s.output' % (task, task)}


# The fixtures wait on `zsh tools/probe.sh`, a script no class names: since the
# seventy-fourth pass `check.sh test` is the `suite` class (Loop 3996's finding).
class OtherHeads(unittest.TestCase):
    """Loop 3996 (the seventy-third pass, DECISIONS 113 §1): `other` read 11.9
    minutes a session, 3965's session waited 82.7 minutes in it, and the table
    could not say whether it was a reading, a subagent, a packet or a sleep.
    The heads line names the waited call's head under the class — the
    backgrounded call whose output the wake read, else the last call."""

    def trace(self):
        t0 = '2026-11-08T09:56:00.000Z'
        t1 = '2026-11-08T10:14:00.000Z'
        t2 = '2026-11-08T10:30:00.000Z'
        t3 = '2026-11-08T10:40:00.000Z'
        return {'transactions': [
            {'ts': t0, 'kind': 'prompt', 'requests': [req(t0)],
             'instructions': [bg('2026-11-08T09:56:01.000Z',
                                 'RON_INSTALL=~/game zsh tools/probe.sh test --release -p rondata --lib > '
                                 '$CLAUDE_JOB_DIR/tmp/full.log 2>&1', t0, 'bxiul41l3')]},
            # The wake reads the task's output file, stamped with the wake
            # request's own ts: the waited call is the backgrounded suite,
            # not the `cat` (6532f55d's 17.6 minutes).
            {'ts': t1, 'kind': 'prompt', 'requests': [req(t1)],
             'instructions': [ins(t1, 'cat /private/tmp/claude-501/x/s/tasks/bxiul41l3.output | head -60', t1),
                              ins('2026-11-08T10:14:05.000Z',
                                  'export PATH=/x:$PATH; cd /a && T=$CLAUDE_JOB_DIR/tmp; '
                                  'python3 -I tools/cant_reach_pins.py $T/full.log', t1)]},
            {'ts': t2, 'kind': 'prompt', 'requests': [req(t2)],
             'instructions': [{'tool': 'Write', 'input': '{"file_path":"/x/golden180.md","content":"## 180."}',
                               'ts': '2026-11-08T10:30:01.000Z', 'ms': 13, 'error': False, 'result': '',
                               'requestId': t2}]},
            {'ts': t3, 'kind': 'prompt', 'requests': [req(t3)], 'instructions': []},
        ]}

    def test_the_heads_name_what_the_other_minutes_waited_on(self):
        row = tranche.fold(self.trace(), gap_s=90, deep_k=300)
        self.assertEqual(row['on'], {'other': 44.0})
        self.assertEqual(row['other_heads'], {'zsh probe.sh': 18.0, 'python3 cant_reach_pins.py': 16.0,
                                              'Write': 10.0})

    def test_a_peek_at_a_running_task_does_not_hide_it_from_the_wake_that_reads_it(self):
        # d9275b73's 13.5 minutes read as `Edit`: the lane `tail`ed the
        # suite's output file mid-run, then edited, then ended its turn; the
        # wake's `cat` of the same file names the suite.
        t0, t1, t2 = '2026-11-08T03:30:00.000Z', '2026-11-08T03:31:40.000Z', '2026-11-08T03:45:31.000Z'
        out = '/private/tmp/claude-501/x/s/tasks/bix1abc.output'
        trace = {'transactions': [
            {'ts': t0, 'kind': 'prompt', 'requests': [req(t0)],
             'instructions': [bg('2026-11-08T03:30:01.000Z', 'zsh tools/probe.sh test --release', t0, 'bix1abc')]},
            {'ts': t1, 'kind': 'meta', 'requests': [req(t1)],
             'instructions': [ins('2026-11-08T03:31:45.000Z', 'tail -5 ' + out, t1),
                              {'tool': 'Edit', 'input': '{"file_path":"docs/SUPPLY.md"}',
                               'ts': '2026-11-08T03:31:55.000Z', 'requestId': t1}]},
            {'ts': t2, 'kind': 'meta', 'requests': [req(t2)],
             'instructions': [ins(t2, 'cat ' + out, t2)]},
        ]}
        row = tranche.fold(trace, gap_s=90, deep_k=300)
        self.assertEqual(row['other_heads'], {'zsh probe.sh': 15.5})

    def test_a_large_other_prints_its_heads_line_and_a_small_one_does_not(self):
        row = tranche.fold(self.trace(), gap_s=90, deep_k=300)
        self.assertEqual(tranche.other_heads_line(row),
                         '         other: zsh probe.sh 18.0 · python3 cant_reach_pins.py 16.0 · Write 10.0')
        # Under the 10-minute floor and under the gate's: no line.
        small = {'on': {'gate': 30.0, 'other': 4.0}, 'other_heads': {'cat': 4.0}}
        self.assertIsNone(tranche.other_heads_line(small))
        # At or above the gate's and over the 2-minute floor: a line.
        self.assertEqual(tranche.other_heads_line({'on': {'gate': 3.0, 'other': 3.0}, 'other_heads': {'git': 3.0}}),
                         '         other: git 3.0')
        self.assertIsNone(tranche.other_heads_line({'on': {'other': 1.9}, 'other_heads': {'git': 1.9}}))

    def test_a_command_s_head(self):
        for command, head in [('export A=1; cd /x && T=$J/tmp; grep -c x y', 'grep'),
                              ('RON_INSTALL=~/g zsh tools/probe.sh test --release', 'zsh probe.sh'),
                              ("python3 - <<'PYEOF'\np=1\nPYEOF", 'python3 -'),
                              ('python3 -I tools/nations_census.py --check', 'python3 nations_census.py'),
                              ('uv run tools/emu/callfn.py 0x1', 'uv callfn.py'),
                              ('/usr/bin/git -C . log', 'git'),
                              ('sleep 600 && tail x', 'sleep')]:
            self.assertEqual(tranche.head_of({'tool': 'Bash', 'input': json.dumps({'command': command})}),
                             head, command)
        # A loop's head is its body's first command.
        self.assertEqual(tranche.head_of({'tool': 'Bash', 'input': json.dumps(
            {'command': 'for f in a b; do cargo test -q $f; done'})}), 'cargo')
        # `lore trace --head 200` cuts the input mid-string: the prefix still names the head.
        cut = json.dumps({'command': 'RON_INSTALL=~/code/fun/attrition/game zsh tools/probe.sh test ' + 'x' * 300})
        self.assertEqual(tranche.head_of({'tool': 'Bash', 'input': cut[:200]}), 'zsh probe.sh')
        self.assertEqual(tranche.head_of({'tool': 'Bash', 'input': '{"command":"cd /a && python3 -I tools/x.py \\"q'}),
                         'python3 x.py')
        self.assertEqual(tranche.head_of({'tool': 'Monitor', 'input': '{}'}), 'Monitor')
        self.assertEqual(tranche.head_of(None), '?')


if __name__ == '__main__':
    unittest.main()


class Captures(unittest.TestCase):
    RUNS = (
        "## run981 — the battery's replacement lobby (2026-10-19, item 3347, `att-3347`)\n"
        "text\n"
        "## run981b — the same lobby, the draw stream (2026-10-19, item 3347, `att-3347`)\n"
        "## run999c — the American word (2026-10-20, item 3374, `att-3374`)\n"
        "## run1 — an old capture with no item\n"
    )

    def test_a_lane_s_captures_are_the_runs_sections_booked_under_its_item(self):
        # Loop 3352: the pass reads captures a landing; nobody counted them.
        self.assertEqual(tranche.captures_of(3347, self.RUNS), ["run981", "run981b"])
        self.assertEqual(tranche.captures_of(3374, self.RUNS), ["run999c"])
        self.assertEqual(tranche.captures_of(3345, self.RUNS), [])


class TheHandoff(unittest.TestCase):
    """The fifty-fourth pass (Loop 3564): the drain's handoff said one
    `DEEP` where three lanes crossed 300 k, and the pass before it said no
    red gate over two. The counts are the tables': `--base <sha>` reads the
    tranche's items off its `Book` commits and prints the handoff's line."""

    SUBJECTS = ['Book 3580 and drain the fifty-fourth tranche at twenty: the Chinese word',
                'Merge worktree-att-3580 (7 commits)',
                'Book 3578: the Korean word 4350 -> 5639 of 5639, whole',
                "Queue: 3562's lobby is an Ancient start capped at Classical",
                'Book 3573: the Persian Medieval twin run1216 whole', 'Merge worktree-att-3573 (3 commits)']

    def test_the_items_are_the_book_commits_oldest_first(self):
        self.assertEqual(tranche.booked_items(self.SUBJECTS), [3573, 3578, 3580])

    def test_a_booking_behind_a_fast_forwarded_lane_is_read(self):
        # The drain of 2026-12-10: item 5173's branch took the trunk in and
        # was merged as a fast-forward, so `--first-parent` ran down the lane
        # and the bookings before it stood on the second parent.
        import os
        import subprocess
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            def git(*argv):
                out = subprocess.run(['git', *argv], cwd=d, capture_output=True, text=True,
                                     env={**os.environ, 'GIT_AUTHOR_NAME': 't', 'GIT_AUTHOR_EMAIL': 't@t',
                                          'GIT_COMMITTER_NAME': 't', 'GIT_COMMITTER_EMAIL': 't@t'})
                self.assertEqual(out.returncode, 0, out.stderr)
                return out.stdout.strip()
            git('init', '-q', '-b', 'trunk')
            git('commit', '-q', '--allow-empty', '-m', 'the pass')
            base = git('rev-parse', 'HEAD')
            git('checkout', '-q', '-b', 'lane')
            git('commit', '-q', '--allow-empty', '-m', 'Item 5173: a rule')
            git('checkout', '-q', 'trunk')
            git('commit', '-q', '--allow-empty', '-m', 'Book 5170: row 92 whole')
            git('checkout', '-q', 'lane')
            git('merge', '-q', '--no-ff', '-m', 'Merge trunk into lane', 'trunk')
            git('checkout', '-q', 'trunk')
            git('merge', '-q', 'lane')
            git('commit', '-q', '--allow-empty', '-m', 'The drain of 2026-12-10: book 5173')
            first = git('log', '--first-parent', '--format=%s', f'{base}..HEAD').splitlines()
            self.assertEqual(tranche.booked_items(first), [5173])
            self.assertEqual(tranche.booked_items(tranche.subjects_since(base, cwd=d)), [5170, 5173])

    def test_a_commit_that_books_two_items_is_two_landings(self):
        # The fifty-ninth pass: `Book 3674 and 3690` and `Book 3677 and 3678`
        # each read as one item, and the drain's handoff line priced 22
        # sessions where 26 had run — 25.54 USD and 164 waiting minutes
        # unread. "and drain" is not an item.
        subjects = ['Book 3674 and 3690: the Greeks whole, the Americans 5678 -> 5701',
                    'Merge worktree-att-3690 (13 commits)',
                    'Book 3677 and 3678: the German Industrial word 4323 -> 4348',
                    'Book 3666, 3667 and drain the tranche at twenty']
        self.assertEqual(tranche.booked_items(subjects), [3666, 3667, 3677, 3678, 3674, 3690])

    def test_an_item_a_booking_only_minted_is_counted_once_where_it_landed(self):
        # Loop 3715 (the sixtieth pass): a residue booking is titled `Book
        # <landed> and <minted>` (`Book 3702 and 3709`, then `Book 3709 and
        # 3712`), and 3709, 3710, 3711 and 3712 each appeared under two
        # bookings with their sessions summed twice — the drain's line read
        # 177.78 USD over 29 sessions where 23 had run. An item's sessions
        # are its own however many bookings name it: once, where it landed.
        subjects = ['Book 3712 and 3714: the Mongol word 3989 -> 4220',
                    'Merge worktree-att-3712 (6 commits)',
                    'Book 3709 and 3712: the owner-9 chain moves two words',
                    'Merge worktree-att-3709 (9 commits)',
                    'Book 3702 and 3709: the Mongols part at 2595']
        self.assertEqual(tranche.booked_items(subjects), [3702, 3709, 3712, 3714])

    def test_a_booking_s_landing_count_is_not_an_item(self):
        # The sixty-ninth tranche titled its bookings `Book 3920, 19 of 20
        # from 02f72df7d: …`, and the list read `3920, 19` as two items:
        # the drain's table summed items 1 to 19's wells and read 38
        # landings over 399 sessions where 19 had landed.
        subjects = ['Book 3920, 19 of 20 from 02f72df7d: chapter 117 closed at 900',
                    'Merge worktree-att-3920 (9 commits)',
                    'Book 3923, 18 of 20 from 02f72df7d: the blind second reading',
                    'Book 3674 and 3690, 7 of 20 from 1234abcd: two co-booked lanes']
        self.assertEqual(tranche.booked_items(subjects), [3674, 3690, 3923, 3920])

    def test_a_booking_spelled_booking_and_a_residue_s_are_read(self):
        # The pass of 2026-11-15: the driver wrote `Booking …` from
        # 2026-11-14 13:27 on, `--base` read no item of fifty bookings, and
        # the handoff carried no table. A residue names its item with a
        # letter suffix or a possessive; "the day's handoff" is no item.
        subjects = ["Booking 4159's twelfth residue: the CEO's tile step marks its owner's economy dirty",
                    "Booking 4279 and the day's handoff: the snowcap keyed apart, 95 → 100 of 106",
                    'Merge worktree-att-4279 (3 commits)',
                    "Booking 4246 and 4159's fifth residue: the mountain's draws are on no card trace",
                    'Booking 4159r3a: launch rows for pieces 1814, 1837, 1851 and 81',
                    'Booking 4264 and 4263: spell from a unit\'s craft button, 2,323 of 2,429 orders',
                    'Book 3920, 19 of 20 from 02f72df7d: chapter 117 closed at 900']
        self.assertEqual(tranche.booked_items(subjects), [3920, 4264, 4263, 4246, 4279, 4159])

    def test_a_booking_under_the_queue_s_prefix_is_read_without_its_parentheses(self):
        # The pass of 2026-11-16 (third): the driver wrote `QUEUE: book N
        # (…); …` for a tranche of twenty and its drain `The drain of …:
        # book N (…)`, `--base` read no item and printed 0 landings. The
        # items are the numbers after `: book`, outside every parenthesis
        # and ahead of the first semicolon: a frame (`1750 -> 4202`), a
        # count (`1,440`) and an item the booking only minted (`; 4313
        # minted`) are none. A step's letter (`4300a`) names its item.
        subjects = ["The drain of 2026-11-16's second tranche: book 4313 (incoming_taunt_who released on "
                    "run1645, LEADERS_HELD_OUT 2 -> 1; packets 107 of 117); the handoff rewritten",
                    'Merge worktree-att-4313 (8 commits)',
                    "QUEUE: book 4300's fourth act (recon4300-2 at DIFFICULTY 4 walked 1750 -> 4202, "
                    "swarm_around_new) and 4305's first act (PANEL_LEADER minted at 0 of 77); 4314 and 4315 minted",
                    "QUEUE: book 4299's first act (LAST_WHO0=1 seats the human at who 1, our walk holds it "
                    "1300 of 1300; no score moved); 4313 minted for the take",
                    "QUEUE: the Checksum line's packets 107 of 114 -> 115 with run1640 named (gate-4300a red)",
                    "QUEUE: book 4300a (run1640's packet: the arm's war branch is local -0x30; an allied human "
                    "is asked 700 WEALTH at DIFFICULTY 2 or more; no score moved); packets: run1640 named",
                    'QUEUE: book 4306 (the national borders drawn: RUN1564_3279_BORDER minted 0 -> 225 of '
                    '1,440; parked 4306a); render takes 4307',
                    'QUEUE: book 4159r19 (good_deeds computed on run1628, LEADERS_HELD_OUT 6 -> 5); '
                    'blind::NEVER 346 -> 347 (CommandPackage::process_tribute@00946d70), open 10 -> 11']
        self.assertEqual(tranche.booked_items(subjects), [4159, 4306, 4299, 4300, 4305, 4313])

    def test_a_booking_s_colon_inside_a_parenthesis_ends_nothing(self):
        # The pass of 2026-11-19 (second): the driver wrote `Book N (… : …)
        # and M (…); … booked as K`. The list stopped at the first colon,
        # inside the parenthesis: it read the frames 1716 and 2921 and the
        # year 2017 as items, found wells of those numbers months old,
        # priced them into the handoff, and never reached 4419 or 4429.
        subjects = ["Book 4425 (groups off_x: Form::compute_dests keeps an off-map member's entry; PACKETS_SCORE "
                    "748 → 771 of 1,053, 23 groups lines) and 4429 (process_attrition's check 6, an ally's ground, "
                    "wired: the sample's units 2112 → 2700, leaders 2112 → 2989); the drain: facing as 4431, the "
                    "sample from units 2700 as 4432",
                    'Merge worktree-att-4429 (7 commits)',
                    "Book 4424 (the sample's world 1716 → 2921: a trained captain's exit lights no disc); units "
                    "and leaders 2112 booked as 4429 for the suite seat",
                    "Book 4417 (first act, no score: the packets' parted ranges by leaf, groups form +0x10 first "
                    "on 45 rows) and 4419 (the sample's groups 927 → 961: Group::normalize drops the deleted "
                    "Lookout); the two meet on a group's form, booked as 4422; 4420 seated",
                    "Book 4414 (the 2017 sample: units 532 → 2112, the Citizen 3/6's THINK order walk_data flags "
                    "byte at range 905); groups 927 booked as 4419 for the suite seat",
                    "Book 4413's eighth game (row 140, run1707, pinned as found: units 1,568 first 1568); 4434 "
                    "narrowed to the results paragraph"]
        self.assertEqual(tranche.booked_items(subjects), [4413, 4414, 4417, 4419, 4424, 4425, 4429])

    def test_a_date_s_year_is_not_an_item(self):
        # The pass of 2026-12-06: the drain's own booking read `Book 5061
        # and the drain of 2026-12-06 at the backstop: …`, the list took the
        # year for item 2026, found a lane of that number from October and
        # priced it into the handoff (8.28 USD, a twenty-fourth landing of
        # twenty-three).
        subjects = ["Book 5061 and the drain of 2026-12-06 at the backstop: the fifteenth declared",
                    "Book 5075, 5076 and 5077: Unit::work's uid test's guard arm"]
        self.assertEqual(tranche.booked_items(subjects), [5075, 5076, 5077, 5061])

    def test_the_handoff_s_line_is_the_table_s_counts(self):
        rows = [{'item': 3567, 'session': 'a', 'peak_k': 328, 'price': 11.91, 'waiting_min': 21.0},
                {'item': 3567, 'session': 'b', 'peak_k': 146, 'price': 2.75, 'waiting_min': 90.9},
                {'item': 3572, 'session': 'c', 'peak_k': 115, 'price': 1.60, 'waiting_min': 23.9}]
        self.assertEqual(tranche.handoff_line(rows, 300),
                         'handoff: 2 landings · one DEEP (3567 at 328 k) · 67.9 minutes waiting a landing · '
                         '8.13 USD a landing (16.26 over 3 sessions)')
        self.assertEqual(tranche.handoff_line(rows[2:], 300),
                         'handoff: 1 landing · no DEEP · 23.9 minutes waiting a landing · '
                         '1.60 USD a landing (1.60 over 1 session)')


if __name__ == '__main__':
    unittest.main()
