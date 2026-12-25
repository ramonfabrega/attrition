"""Runner failure and restoration tests; all install/profile data is authored."""
from pathlib import Path
import tempfile
import time
import traceback
from types import SimpleNamespace
import unittest
from unittest.mock import patch
import json
import os
import signal
import struct
import subprocess
import sys
import unattended_capture as runner


class RunnerTest(unittest.TestCase):
    def test_a_launch_under_a_background_manager_is_refused_and_names_the_driver(self):
        # Loop 3334 (the forty-fifth pass): a click-free capture launched
        # straight from a session dies in 3.8 s on `nodrv_CreateWindow` and
        # reads as a renderer failure (ORACLE, "The click-free lane needs a
        # window"); 3329 lost two launches to it. `launchctl managername`
        # reads `Aqua` through RonDriver.app and `Background` from a
        # session's tree (measured 2026-10-19, both ways), so the tool
        # refuses before it stages and names `viadriver.sh`.
        why = runner.refused_launch_context('Background')
        self.assertIn('Background', why)
        self.assertIn('viadriver.sh', why)
        self.assertIn('nodrv_CreateWindow', why)
        self.assertIsNone(runner.refused_launch_context('Aqua'))
        # Unknown (not macOS, or launchctl missing): not refused here.
        self.assertIsNone(runner.refused_launch_context(None))
        def run(command, **kwargs):
            self.assertEqual(command, ['launchctl', 'managername'])
            return SimpleNamespace(stdout='Aqua\n', returncode=0)
        self.assertEqual(runner.launchd_manager(run=run), 'Aqua')
        def missing(command, **kwargs):
            raise FileNotFoundError(command[0])
        self.assertIsNone(runner.launchd_manager(run=missing))

    def test_the_pace_line_projects_the_end_frame_against_the_timeout(self):
        # Loop 2874 (2832's line): a golden take with `WORLD=6,CITIES=5` ran
        # at about a frame a second and met the lane's hour at 1219 of 1260
        # with no receipt. The runner says the pace once it has a minute of
        # frames, and says when the endpoint lies past the timeout.
        self.assertIsNone(runner.pace_line(10, 20.0, 1260, 3600), 'under a minute of frames: no estimate')
        self.assertIsNone(runner.pace_line(0, 90.0, 1260, 3600), 'no frame yet: no estimate')
        self.assertEqual(runner.pace_line(61, 61.0, 1260, 3600),
                         'pace: 61 frames in 61 s (1.0/s); --end-frame 1260 at this pace in about 1260 s, --timeout 3600')
        self.assertEqual(runner.pace_line(60, 120.0, 1260, 600),
                         'pace: 60 frames in 120 s (0.5/s); --end-frame 1260 at this pace in about 2520 s, '
                         'which exceeds --timeout 600 — trim the `end:` set or raise the timeout')
        with tempfile.TemporaryDirectory() as d:
            trace = Path(d) / 'rontrace.log'
            self.assertIsNone(runner.trace_frames_so_far(trace), 'no file')
            import struct
            rows = [struct.pack('<8I', 0x544E4F52, 2, 0x400000, 0, 0, 0, 0, 0)]
            for f in range(0, 7):
                rows.append(struct.pack('<8I', 2, f, 0, 0, 0, 0, 0, f))
                rows.append(struct.pack('<8I', 1, f, 9, 9, 9, 9, 9, 9))
            trace.write_bytes(b''.join(rows))
            self.assertEqual(runner.trace_frames_so_far(trace), 6)
            trace.write_bytes(b''.join(rows) + b'\x00' * 7)
            self.assertEqual(runner.trace_frames_so_far(trace), 6, 'a torn tail is read up to its last whole record')

    def test_a_take_held_past_its_end_frame_is_ended_by_the_runner(self):
        # Loop 3938 (3932's line, parked 3932c): run1518, a `cover=1` take to
        # 1100, wrote blocks 615-1099 whole and then held pool lane 1 until
        # the runner's 3600 s `TimeoutExpired`, an hour no other lane could
        # capture in. The runner reads the trace's frame against the end
        # frame and ends the game itself once a grace has passed.
        v = runner.end_frame_verdict
        self.assertEqual(v(None, 1100, None, 10.0), (None, None), 'no trace yet')
        self.assertEqual(v(1099, 1100, None, 10.0), (None, None), 'short of the end frame')
        self.assertEqual(v(1100, 0, None, 10.0), (None, None), 'no end frame asked')
        self.assertEqual(v(1100, 1100, None, 10.0), (10.0, None), 'the end frame first seen: the clock starts')
        self.assertEqual(v(1100, 1100, 10.0, 10.0 + runner.END_FRAME_GRACE - 1), (10.0, None), 'inside the grace')
        self.assertEqual(v(1103, 1100, 10.0, 10.0 + runner.END_FRAME_GRACE), (10.0, 'end'), 'held past the grace')
        self.assertEqual(runner.END_FRAME_GRACE, 120)

    def test_a_default_timeout_extends_to_the_pace_lines_estimate(self):
        # Loop 3401b (item 3393): run1014's first detail take printed a pace
        # line past the default 180 s and was killed at it, and the leftover
        # output refused a retake under its name. A timeout nobody gave
        # extends itself, once, to the estimate x 1.25 + 60 s; an explicit
        # one is never changed, and none is ever shortened.
        self.assertEqual(runner.DEFAULT_TIMEOUT, 180)
        self.assertEqual(runner.effective_timeout(True, 180, 400), 560, '400 x 1.25 + 60')
        self.assertEqual(runner.effective_timeout(True, 180, 401), 562, 'rounded up, never short')
        self.assertEqual(runner.effective_timeout(False, 180, 400), 180, 'an explicit --timeout stands')
        self.assertEqual(runner.effective_timeout(True, 180, 50), 180, 'a short estimate never shortens it')
        self.assertEqual(runner.effective_timeout(True, 180, None), 180, 'no estimate yet')
        self.assertEqual(runner.pace_estimate(60, 120.0, 1260), 2520)
        self.assertIsNone(runner.pace_estimate(10, 20.0, 1260))
        said = runner.pace_line(60, 120.0, 1260, 3210, raised_from=180)
        self.assertEqual(said, 'pace: 60 frames in 120 s (0.5/s); --end-frame 1260 at this pace in about '
                               '2520 s, --timeout raised to 3210 from the default 180')
        ap = runner.argparse.ArgumentParser()
        ap.add_argument('--timeout', type=int, default=None)
        for argv, want in (([], (180, True)), (['--timeout', '180'], (180, False)),
                           (['--timeout', '900'], (900, False))):
            args = ap.parse_args(argv)
            runner.settle_timeout(args)
            self.assertEqual((args.timeout, args.timeout_defaulted), want, argv)

    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name)
        # The lane lock the runner takes (parked 1234) lives in the prefix;
        # here the prefix is the temporary directory, never `~/wine-ron`.
        env=patch.dict(os.environ,{'RON_WINEPREFIX':str(self.root),'RON_LANE_LOCK':str(self.root/'.lane.lock'),
                                   'RON_WINE_BIN':'/usr/bin/true','RON_LANE_HOLDER':'unattended_capture',
                                   # The launch line wakes the display (2026-12-21); never here.
                                   'RON_CAFFEINATE':'/nonexistent/caffeinate',
                                   'RON_LANES_ROOT':str(self.root)})
        env.start();self.addCleanup(env.stop)
        os.environ.pop('RON_LANE_TAKEN',None)

    def lane_state(self):
        return subprocess.run(['zsh','-c',f'source {runner.ROOT}/tools/gamelog/winelaunch.sh; ron_lane_state'],
                              capture_output=True,text=True).stdout.strip()

    def test_the_lane_is_held_for_the_runner_through_its_restore(self):
        # Parked 1234: run467's game had exited, the launch line's lock read
        # `stale`, and 1221's long trace launched while the runner's
        # `finally` was restoring the profile. The runner takes the lane for
        # its own pid, so the lane is held while the runner lives — the
        # restore included — its own launches carry the pid and go, and it
        # releases the lane at the end, so a waiter sees `free`.
        self.assertEqual(self.lane_state(),'free')
        with runner.capture_lane(self.root):
            state=self.lane_state()
            # The runner's takes are the pool's (item 1569), and say so.
            self.assertTrue(state.startswith('held by pool unattended_capture since'),state)
            self.assertIn(f'(pid {os.getpid()},',state)
            self.assertEqual(os.environ.get('RON_LANE_TAKEN'),str(os.getpid()))
            log=self.root/'wine.log'
            run=subprocess.run(['zsh','-c',runner.LAUNCH,'test',str(runner.ROOT/'tools/gamelog/winelaunch.sh'),
                                str(log),'/usr/bin/true'],capture_output=True,text=True)
            self.assertEqual(run.returncode,0,run.stderr)
            self.assertEqual((self.root/'.lane.lock').read_text().split('\n')[2],str(os.getpid()))
            other=subprocess.run(['zsh','-c',f'source {runner.ROOT}/tools/gamelog/winelaunch.sh; ron_wine {log}; echo rc=$?'],
                                 env={k:v for k,v in os.environ.items() if k!='RON_LANE_TAKEN'},
                                 capture_output=True,text=True)
            self.assertIn('rc=75',other.stdout,other.stderr)
        self.assertEqual(self.lane_state(),'free')
        self.assertIsNone(os.environ.get('RON_LANE_TAKEN'))

    def test_a_held_lane_refuses_the_runner_before_it_stages(self):
        (self.root/'.lane.lock').write_text(f'{os.getppid()}\nanother lane since now\n')
        with self.assertRaises(BlockingIOError):
            with runner.capture_lane(self.root): pass

    def test_launch_forwards_exact_arguments_with_spaces(self):
        helper=self.root/'launch helper.zsh';log=self.root/'launch args.log'
        helper.write_text('setopt NO_BG_NICE\nron_wine() {\n printf "%s\\n" "$@" > "$1"\n /usr/bin/true &\n RON_WINE_PID=$!\n}\n')
        subprocess.run(['zsh','-c',runner.LAUNCH,'test',str(helper),str(log),
                        '/authored game.exe',*runner.LAUNCH_ARGS],check=True)
        self.assertEqual(log.read_text().splitlines(),
                         [str(log),'/authored game.exe','-automation','+skipIntro'])

    def test_capture_lane_refuses_second_owner_then_releases(self):
        with runner.capture_lane(self.root):
            with self.assertRaises(BlockingIOError):
                with runner.capture_lane(self.root): pass
        with runner.capture_lane(self.root): pass

    def test_a_pinned_lane_waits_when_asked_and_refuses_when_the_time_is_up(self):
        # Item 4961: `RON_CAPTURE_LANE=1` with `RON_LANE_WAIT=3600` refused at
        # once while run1946's runner held lane 1. Asked to wait, the take is
        # given when the holder lets go; the wait over, it refuses as before.
        import threading
        go=threading.Event();held=threading.Event()
        def holder():
            with runner.capture_lane(self.root):
                held.set();go.wait(10)
        t=threading.Thread(target=holder);t.start()
        try:
            self.assertTrue(held.wait(10))
            started=time.monotonic()
            with self.assertRaises(BlockingIOError):
                with runner.capture_lane(self.root,wait_seconds=0.3,poll=0.1): pass
            self.assertGreaterEqual(time.monotonic()-started,0.3)
            threading.Timer(0.3,go.set).start()
            with runner.capture_lane(self.root,wait_seconds=10,poll=0.1):
                self.assertEqual(os.environ.get('RON_LANE_TAKEN'),str(os.getpid()))
        finally:
            go.set();t.join()
        self.assertEqual(self.lane_state(),'free')

    def test_receipt_reads_the_call_window_from_the_cfg(self):
        # 649: run157's receipt said `callwin: null` off the arguments while
        # its `rontrace.cfg` carried `callwin=0-1200` and the trace held the
        # calls. The receipt reads the file the tracer reads.
        (self.root/'rontrace.cfg').write_text('cover=0\ncallwin=0-1200\n')
        self.assertEqual(runner.staged_callwin(self.root), [0, 1200])
        (self.root/'rontrace.cfg').write_text('cover=0\n')
        self.assertIsNone(runner.staged_callwin(self.root))
        self.assertIsNone(runner.staged_callwin(self.root/'never-staged'))

    def test_missing_backup_cannot_claim_restoration(self):
        with self.assertRaisesRegex(ValueError,'incomplete settings backup'):
            runner.verify_restored(self.root/'missing',self.root)

    def test_map_edits_validate_before_writing(self):
        profile=self.root/'profile';(profile/'PlayerProfile').mkdir(parents=True)
        path=profile/'PlayerProfile'/'Player.dat'
        original=b'<MAP_STYLE>14</MAP_STYLE>\r\n<MAP_STYLE value="14"/>\r\n<MAP_STYLE value="14"/>\r\n'
        path.write_bytes(original)
        runner.set_map(profile,18)
        self.assertEqual(path.read_bytes(),original.replace(b'14',b'18'))
        path.write_bytes(original.replace(b'<MAP_STYLE>14</MAP_STYLE>',b''))
        before=path.read_bytes()
        with self.assertRaises(ValueError):runner.set_map(profile,18)
        self.assertEqual(path.read_bytes(),before)

    def test_identity_and_closing_are_required(self):
        log=self.root/'game.log'
        log.write_text(' MAP_STYLE 18\nBEGIN FRAME 37\n GameInfo closing\n')
        self.assertEqual(runner.verify_game(log,18,36)['map_style'],18)
        with self.assertRaises(ValueError):runner.verify_game(log,18,36,12345)
        log.write_text(log.read_text()+' (int)seed 12345\n')
        self.assertEqual(runner.verify_game(log,18,36,12345)['seed_observed'],[12345])
        with self.assertRaises(ValueError):runner.verify_game(log,14,36)
        with self.assertRaises(ValueError):runner.verify_game(log,18,37)
        log.write_text('MAP_STYLE 18\n')
        with self.assertRaises(ValueError):runner.verify_game(log,18,36)

    def test_seat_tribes_set_each_computer_slot_and_refuse_a_human_one(self):
        profile=self.root/'profile';(profile/'PlayerProfile').mkdir(parents=True)
        path=profile/'PlayerProfile'/'Player.dat'
        original=(b'<LAST_SLOT0 value="0"/><LAST_SLOT1 value="1"/><LAST_SLOT2 value="1"/>'
                  b'<XPACK_LAST_TRIBE0 value="4"/><XPACK_LAST_TRIBE1 value="24"/><XPACK_LAST_TRIBE2 value="24"/>')
        path.write_bytes(original)
        runner.set_seat_tribes(profile,[(1,5),(2,7)])
        self.assertEqual(path.read_bytes(),original.replace(b'TRIBE1 value="24"',b'TRIBE1 value="5"')
                         .replace(b'TRIBE2 value="24"',b'TRIBE2 value="7"'))
        for bad in ([(0,5)],[(3,5)],[(1,24)]):
            path.write_bytes(original)
            with self.assertRaises(ValueError):runner.set_seat_tribes(profile,bad)

    def test_a_reseated_human_swaps_the_colour_column_and_reads_its_seats_back(self):
        # Item 4299: `--human-who 1` writes LAST_WHO0 1 and LAST_WHO1 0 (each
        # found once, so `--profile` cannot), and the read-back follows
        # `setup_game`'s solo counter: slot 1 is who 0, slot 2 who 2.
        self.assertEqual(runner.solo_whos(0, 3), [0, 1, 2])
        self.assertEqual(runner.solo_whos(1, 3), [1, 0, 2])
        self.assertEqual(runner.solo_whos(3, 5), [3, 0, 1, 2, 4])
        profile=self.root/'profile';(profile/'PlayerProfile').mkdir(parents=True)
        path=profile/'PlayerProfile'/'Player.dat'
        original=b'<LAST_WHO0 value="0"/><LAST_WHO1 value="1"/><LAST_WHO2 value="2"/>'
        path.write_bytes(original)
        runner.set_human_who(profile,1)
        self.assertEqual(path.read_bytes(),b'<LAST_WHO0 value="1"/><LAST_WHO1 value="0"/><LAST_WHO2 value="2"/>')
        path.write_bytes(original+original)
        with self.assertRaises(ValueError):runner.set_human_who(profile,1)
        log=self.root/'gamelog.txt'
        log.write_text(
            ' BEGIN GAMEINFO\n  PLAYERS 2\n'
            '  BEGIN PLAYER\n   flags 7\n   tribe 4\n   who 1\n  BEGIN PLAYER\n   flags 1\n   tribe 10\n   who 0\n'
            '  BEGIN PLAYER\n   flags 1\n   tribe 13\n   who 2\n'
            'BEGIN GAME\n MAP_STYLE 18\n (int)seed 12345\nBEGIN FRAME 37\n GameInfo closing\n')
        got=runner.verify_game(log,18,36,12345,seat_tribes=[(1,10),(2,13)],seats=3,human_who=1)
        self.assertEqual(len(got['players']),3)
        with self.assertRaisesRegex(ValueError,'human seat'):
            runner.verify_game(log,18,36,12345,human_who=0)
        with self.assertRaisesRegex(ValueError,'seat tribe'):
            runner.verify_game(log,18,36,12345,seat_tribes=[(1,10),(2,13)])

    def test_ai_nation_edit_requires_one_computer_slot_and_changes_only_its_tribe(self):
        profile=self.root/'profile';(profile/'PlayerProfile').mkdir(parents=True)
        path=profile/'PlayerProfile'/'Player.dat'
        original=b'<LAST_SLOT1 value="1"/><XPACK_LAST_TRIBE0 value="4"/><XPACK_LAST_TRIBE1 value="24"/>'
        path.write_bytes(original)
        runner.set_ai_tribe(profile,10)
        self.assertEqual(path.read_bytes(),original.replace(b'TRIBE1 value="24"',b'TRIBE1 value="10"'))
        for bad in (original.replace(b'SLOT1 value="1"',b'SLOT1 value="0"'),
                    original+original,original.replace(b'XPACK_LAST_TRIBE1',b'missing')):
            path.write_bytes(bad)
            with self.assertRaises(ValueError):runner.set_ai_tribe(profile,10)
            self.assertEqual(path.read_bytes(),bad)

    def test_a_rise_key_is_written_on_every_take_with_its_default(self):
        # Item 3492 (Loop 3488's rule): `--rise AutoSaveLoad=650` writes the
        # key; a take without it writes the stated default, so a later take
        # on the lane never inherits a 650; a key with no stated default is
        # refused before a byte is written.
        profile=self.root/'profile';profile.mkdir()
        rise=profile/'rise.ini'
        original='[RISE OF NATIONS]\nAllowLogs=1\nAutoSaveLoad=0\nSeed (0 for random)=12345\n'
        rise.write_text(original)
        self.assertEqual(runner.set_rise(profile,['AutoSaveLoad=650']),{'AutoSaveLoad':650})
        self.assertEqual(rise.read_text(),original.replace('AutoSaveLoad=0','AutoSaveLoad=650'))
        self.assertEqual(runner.set_rise(profile,[]),{'AutoSaveLoad':0})
        self.assertEqual(rise.read_text(),original)
        rise.write_text(original.replace('AutoSaveLoad=0','AutoSaveLoad=650'))
        runner.set_rise(profile,[])
        self.assertEqual(rise.read_text(),original)
        for pairs in (['StartReveal=1'],['AllowLogs=0']):
            with self.assertRaises(ValueError):runner.set_rise(profile,pairs)
            self.assertEqual(rise.read_text(),original)
        rise.write_text('[RISE OF NATIONS]\nAllowLogs=1\n')
        with self.assertRaises(ValueError):runner.set_rise(profile,[])

    def test_a_rise2_key_is_written_on_every_take_with_its_default(self):
        # Loop 3488: every pool lane's rise2.ini sets `StartReveal=1`
        # (`Game::solo_checks@00588110` ORs it into `gamec->semaphore` bit 1)
        # and no repo tool wrote it. Every take writes RISE2_DEFAULTS — the
        # observed 1, so no take's behaviour changes — and `--rise2 KEY=N`
        # over it; a key with no stated default is refused before a write.
        self.assertEqual(runner.RISE2_DEFAULTS, {'StartReveal': 1})
        # rise2.ini is in the staged backup set the restore verifies.
        self.assertIn('rise2.ini', runner.live_session.NAMES)
        profile=self.root/'profile2';profile.mkdir()
        rise2=profile/'rise2.ini'
        original='[RISE OF NATIONS]\nEditorMode=0\nStartReveal=1\nCheatsAllowed=0\n'
        rise2.write_text(original)
        self.assertEqual(runner.set_rise2(profile,['StartReveal=0']),{'StartReveal':0})
        self.assertEqual(rise2.read_text(),original.replace('StartReveal=1','StartReveal=0'))
        # The next take without the flag never inherits the 0.
        self.assertEqual(runner.set_rise2(profile,[]),{'StartReveal':1})
        self.assertEqual(rise2.read_text(),original)
        for pairs in (['AutoSaveLoad=0'],['EditorMode=1']):
            with self.assertRaises(ValueError):runner.set_rise2(profile,pairs)
            self.assertEqual(rise2.read_text(),original)
        rise2.write_text('[RISE OF NATIONS]\nEditorMode=0\n')
        with self.assertRaises(ValueError):runner.set_rise2(profile,[])
        # The parser takes the flag, repeatable, as --rise is.
        args=runner.parser().parse_args(['-','out','-','--rise2','StartReveal=0'])
        self.assertEqual(args.rise2,['StartReveal=0'])

    def test_a_rise2_line_is_written_verbatim_in_place_of_its_key(self):
        # Item 5422: the four ClickDrag keys the game writes back, each
        # replaced by the given line byte for byte (spaces, quotes, case),
        # since the host's lexing of it is what the take reads; the varied
        # file the take used is the one checked here.
        profile=self.root/'profile3';profile.mkdir()
        rise2=profile/'rise2.ini'
        original=('[RISE OF NATIONS]\nStartReveal=1\nClickDragTiming=5\nClickDragLowSensitive=20\n'
                  'ClickDragHighSensitive=64\nClickDragRightSensitive=6\n')
        rise2.write_text(original)
        varied=Path(__file__).with_name('rise2-clickdrag-5422.txt')
        lines=varied.read_text().split('\n')[:4]
        self.assertEqual(runner.set_rise2_lines(profile,varied),lines)
        self.assertEqual(rise2.read_text(),'[RISE OF NATIONS]\nStartReveal=1\n'+'\n'.join(lines)+'\n')
        # Item 5430: a key's several lines (a duplicate, a line with no `=`)
        # are written together where its one line stood.
        rise2.write_text(original)
        varied5430=Path(__file__).with_name('rise2-clickdrag-5430.txt')
        lines=[l for l in varied5430.read_text().split('\n') if l.strip()]
        self.assertEqual(runner.set_rise2_lines(profile,varied5430),lines)
        self.assertEqual(rise2.read_text(),'[RISE OF NATIONS]\nStartReveal=1\n'+'\n'.join(lines)+'\n')
        # A key outside the four, a key's lines apart, or a key the file
        # lacks is refused before a byte is written.
        for bad in ('StartReveal=0\n','ClickDragTiming=1\nClickDragLowSensitive=3\nclickdragtiming=2\n',
                    'Seed=4\n','ClickDragTiming=1\nStartReveal\n'):
            rise2.write_text(original)
            f=self.root/'bad.txt';f.write_text(bad)
            with self.assertRaises(ValueError):runner.set_rise2_lines(profile,f)
            self.assertEqual(rise2.read_text(),original)
        rise2.write_text('[RISE OF NATIONS]\nStartReveal=1\n')
        with self.assertRaises(ValueError):runner.set_rise2_lines(profile,varied)
        args=runner.parser().parse_args(['-','out','-','--rise2-lines',str(varied)])
        self.assertEqual(args.rise2_lines,str(varied))

    def test_a_take_removes_only_the_saves_it_added(self):
        # Item 3492: `AutoSaveLoad`'s save lands in the launch's working
        # directory (run1115's `autosaveload.svx`); the runner removes what
        # the take added and names it with its digest.
        output=self.root/'map-14';output.mkdir()
        kept=output/'kept.svx';kept.write_text('x')
        other=output/'rontrace.log'
        before=runner.save_files(output)
        new=output/'autosaveload.svx';new.write_text('y');other.write_text('z')
        removed=runner.remove_new_saves(output,before)
        self.assertEqual([r['path'] for r in removed],[str(new)])
        self.assertEqual(removed[0]['bytes'],1)
        self.assertFalse(new.exists())
        self.assertTrue(kept.exists() and other.exists())
        self.assertEqual(runner.remove_new_saves(output,runner.save_files(output)),[])

    def test_a_bound_key_is_written_into_the_empty_keys_and_nothing_else(self):
        # Item 3442: `--bindkey` writes bindkey.py's element into the lane's
        # staged profile; anything but one empty <KEYS/> or a known action is
        # refused before a byte is written.
        install=self.root/'install';(install/'data').mkdir(parents=True)
        (install/'data'/'playerprofile.xml').write_text(
            '<KEY enum="FORM_E_RIGHT" dependent="0"></KEY><KEY enum="OPTION_FORM"></KEY>')
        profile=self.root/'profile';(profile/'PlayerProfile').mkdir(parents=True)
        path=profile/'PlayerProfile'/'Player.dat'
        original=b'<ROOT><MAP_STYLE value="14"/><KEYS/></ROOT>'
        path.write_bytes(original)
        runner.bind_keys(profile,install,['FORM_E_RIGHT=120','OPTION_FORM=122'])
        self.assertEqual(path.read_bytes(),
            b'<ROOT><MAP_STYLE value="14"/><KEYS>'
            b'<KEY enum="FORM_E_RIGHT" dependent="-1"><INPUT key="120" mouse="0" ctrl="0" shift="0" alt="0"/></KEY>'
            b'<KEY enum="OPTION_FORM" dependent="-1"><INPUT key="122" mouse="0" ctrl="0" shift="0" alt="0"/></KEY>'
            b'</KEYS></ROOT>')
        for bad,pairs in ((original.replace(b'<KEYS/>',b'<KEYS></KEYS>'),['FORM_E_RIGHT=120']),
                          (original,['FORM_E_LEFT=120']),
                          (original,['FORM_E_RIGHT=120','FORM_E_RIGHT=121']),
                          (original,['FORM_E_RIGHT=0'])):
            path.write_bytes(bad)
            with self.assertRaises(ValueError):runner.bind_keys(profile,install,pairs)
            self.assertEqual(path.read_bytes(),bad)
        path.write_bytes(original)
        runner.bind_keys(profile,install,[])
        self.assertEqual(path.read_bytes(),original)

    def test_nation_receipt_reads_players_instead_of_trusting_the_profile(self):
        log=self.root/'game.log'
        good=('  BEGIN PLAYER\n   flags 7\n   tribe 4\n   who 0\n  Player\n'
              '  BEGIN PLAYER\n   flags 1\n   tribe 10\n   who 1\n  AI\n'
              'BEGIN GAME\n MAP_STYLE 18\n (int)seed 12345\n'
              'BEGIN FRAME 37\n GameInfo closing\n')
        log.write_text(good)
        self.assertEqual(runner.verify_game(log,18,36,12345,ai_tribe=10)['players'],
                         [{'who':0,'tribe':4,'flags':7},{'who':1,'tribe':10,'flags':1}])
        for bad in (good.replace('tribe 10','tribe 11'),good.replace('flags 1','flags 7'),
                    good.replace('tribe 4','tribe 5'),good.replace('who 1','who 2')):
            log.write_text(bad)
            with self.assertRaisesRegex(ValueError,'player'):runner.verify_game(log,18,36,12345,ai_tribe=10)

    def test_a_twin_pins_its_sibling_s_tribe_and_lobby_from_the_read_back(self):
        # Loop 3928 (the sixty-ninth pass): run1508b and run1509b seated
        # who=1 as tribe 2 where their siblings drew 11, and run1515b took
        # the pool lane's stale lobby (DIFFICULTY 5 … against run1512's
        # 0, 1, 0, 7) — a twin given nothing inherits the lane's last take.
        # `--twin` pins both from the sibling's own read-back, never from
        # what the sibling was asked for.
        sib = self.root/'ch118'
        (sib/'map-14').mkdir(parents=True)
        (sib/'map-14'/'gamelog.txt').write_text(
            'BEGIN GAME INFO\n Player\n WHO =  0\n BEGIN GAMEINFO\n  TEAM_STYLE 1\n  MAP_STYLE 14\n  PLAYERS 1\n'
            '  DIFFICULTY 0\n  STARTING_RESOURCES 1\n  STARTING_RESOURCES2 1\n  STARTING_TECHNOLOGY 0\n'
            '  STARTING_TECHNOLOGY2 1\n  ENDING_TECHNOLOGY 7\n'
            '  BEGIN PLAYER\n   flags 7\n   tribe 4\n   who 0\n  BEGIN PLAYER\n   flags 1\n   tribe 11\n   who 1\n'
            'BEGIN GAME\n  DIFFICULTY 5\n')
        report = {'success': True, 'map_style': 14, 'gamelog': 'gamelog.txt', 'ai_tribe_requested': None,
                  'lobby': [], 'players': [{'who': 0, 'tribe': 4, 'flags': 7}, {'who': 1, 'tribe': 11, 'flags': 1}]}
        (sib/'receipt.json').write_text(json.dumps([report]))
        self.assertEqual(runner.twin_pins(sib), (((1, 11),), {'PLAYERS': 1, 'DIFFICULTY': 0, 'STARTING_RESOURCES': 1,
                                                             'STARTING_TECHNOLOGY': 0, 'ENDING_TECHNOLOGY': 7}))
        # The pins fill what the take did not pass, and never override what it did;
        # a two-seat sibling still pins slot 1 as `--ai-tribe` (item 3976).
        args = SimpleNamespace(ai_tribe=None, lobby=['DIFFICULTY=5'], twin=sib)
        runner.apply_twin(args)
        self.assertEqual((args.ai_tribe, args.seats), (11, 2))
        self.assertEqual(args.lobby, ['DIFFICULTY=5', 'PLAYERS=1', 'STARTING_RESOURCES=1', 'STARTING_TECHNOLOGY=0',
                                      'ENDING_TECHNOLOGY=7'])
        args = SimpleNamespace(ai_tribe=3, lobby=None, twin=sib)
        runner.apply_twin(args)
        self.assertEqual((args.ai_tribe, len(args.lobby)), (3, 5))
        # A sibling with no successful take, no computer slot, or a gamelog
        # short of a field is refused by name.
        (sib/'receipt.json').write_text(json.dumps([dict(report, success=False)]))
        with self.assertRaisesRegex(ValueError, 'successful'): runner.twin_pins(sib)
        (sib/'receipt.json').write_text(json.dumps([dict(report, players=report['players'][:1])]))
        with self.assertRaisesRegex(ValueError, 'slot 1'): runner.twin_pins(sib)
        (sib/'receipt.json').write_text(json.dumps([report]))
        (sib/'map-14'/'gamelog.txt').write_text('BEGIN GAMEINFO\n  DIFFICULTY 0\nBEGIN GAME\n')
        with self.assertRaisesRegex(ValueError, 'STARTING_RESOURCES'): runner.twin_pins(sib)
        with self.assertRaisesRegex(ValueError, 'receipt'): runner.twin_pins(self.root/'nowhere')

    def test_a_twin_pins_every_seat_of_run1542_s_three_seat_lobby(self):
        # Item 3976 (3971's "for the Loop"): run1542b's first take passed
        # `--twin` on run1542's three-seat lobby (human Nubians, computers
        # 10 and 13); `twin_pins` pinned slot 1 alone as a two-seat
        # `--ai-tribe`, and `verify_game` raised `player read-back mismatch`
        # after the game had run, with no receipt. The twin pins every seat
        # the sibling read back, and the seat count as the lobby's PLAYERS.
        sib = Path.home()/'ron-golden'/'run1542'
        if not (sib/'receipt.json').is_file():
            self.skipTest(f'{sib} is not on this machine (the golden archive holds run1542)')
        seats, lobby = runner.twin_pins(sib)
        self.assertEqual(seats, ((1, 10), (2, 13)))
        self.assertEqual(lobby, {'PLAYERS': 2, 'DIFFICULTY': 0, 'STARTING_RESOURCES': 7,
                                 'STARTING_TECHNOLOGY': 7, 'ENDING_TECHNOLOGY': 7})
        args = SimpleNamespace(ai_tribe=None, seat_tribes=None, lobby=None, twin=sib)
        runner.apply_twin(args)
        self.assertIsNone(args.ai_tribe)
        self.assertEqual(args.seat_tribes, [(1, 10), (2, 13)])
        self.assertEqual(args.seats, 3)
        self.assertIn('PLAYERS=2', args.lobby)
        # The sibling's own gamelog passes the read-back the twin's pins ask for.
        got = runner.verify_game(sib/'map-7'/'gamelog.txt', 7, 2600, 12345, ai_tribe=args.ai_tribe,
                                 seat_tribes=args.seat_tribes, lobby=args.lobby, seats=args.seats)
        self.assertEqual(len(got['players']), 3)

    def test_a_three_seat_twin_pins_each_seat_and_verifies_the_count(self):
        # Item 3976, authored: a sibling with two computer seats pins both
        # as seat tribes (never `--ai-tribe`, whose read-back demands two
        # players), keeps a seat the take passed itself, refuses an
        # `--ai-tribe` beside it, and `verify_game` reads the count back.
        sib = self.root/'ch127'
        (sib/'map-7').mkdir(parents=True)
        (sib/'map-7'/'gamelog.txt').write_text(
            ' BEGIN GAMEINFO\n  PLAYERS 2\n  DIFFICULTY 0\n  STARTING_RESOURCES 7\n  STARTING_TECHNOLOGY 7\n'
            '  ENDING_TECHNOLOGY 7\n'
            '  BEGIN PLAYER\n   flags 7\n   tribe 4\n   who 0\n  BEGIN PLAYER\n   flags 1\n   tribe 10\n   who 1\n'
            '  BEGIN PLAYER\n   flags 1\n   tribe 13\n   who 2\n'
            'BEGIN GAME\n MAP_STYLE 7\n (int)seed 12345\nBEGIN FRAME 37\n GameInfo closing\n')
        players = [{'who': 0, 'tribe': 4, 'flags': 7}, {'who': 1, 'tribe': 10, 'flags': 1},
                   {'who': 2, 'tribe': 13, 'flags': 1}]
        report = {'success': True, 'map_style': 7, 'gamelog': 'gamelog.txt', 'players': players}
        (sib/'receipt.json').write_text(json.dumps([report]))
        args = SimpleNamespace(ai_tribe=None, seat_tribes=[(2, 5)], lobby=['PLAYERS=2'], twin=sib)
        runner.apply_twin(args)
        self.assertEqual((args.ai_tribe, args.seat_tribes, args.seats), (None, [(2, 5), (1, 10)], 3))
        self.assertEqual(args.lobby.count('PLAYERS=2'), 1)
        with self.assertRaisesRegex(ValueError, 'ai-tribe'):
            runner.apply_twin(SimpleNamespace(ai_tribe=3, seat_tribes=None, lobby=None, twin=sib))
        log = sib/'map-7'/'gamelog.txt'
        self.assertEqual(len(runner.verify_game(log, 7, 36, 12345, seat_tribes=[(1, 10), (2, 13)],
                                                seats=3)['players']), 3)
        with self.assertRaisesRegex(ValueError, 'seat'):
            runner.verify_game(log, 7, 36, 12345, seats=2)

    def test_a_lobby_pair_is_read_back_from_the_gamelog(self):
        # Loop 3928: a take that asked for a lobby field verifies the
        # gamelog's own GAMEINFO value, as it does the tribe (item 3774);
        # a key outside the four read-back fields (a melee's PLAYERS=2
        # reads back as PLAYERS 1) is not asked.
        log = self.root/'game.log'
        head = ' BEGIN GAMEINFO\n  PLAYERS 1\n  DIFFICULTY 0\n  STARTING_RESOURCES 1\n  STARTING_TECHNOLOGY 0\n  ENDING_TECHNOLOGY 7\n'
        tail = 'BEGIN GAME\n MAP_STYLE 18\n (int)seed 12345\n  DIFFICULTY 5\nBEGIN FRAME 37\n GameInfo closing\n'
        log.write_text(head + tail)
        good = ['DIFFICULTY=0', 'ENDING_TECHNOLOGY=7', 'PLAYERS=2']
        self.assertEqual(runner.verify_game(log, 18, 36, 12345, lobby=good)['lobby_read'],
                         {'DIFFICULTY': 0, 'ENDING_TECHNOLOGY': 7})
        with self.assertRaisesRegex(ValueError, 'lobby'):
            runner.verify_game(log, 18, 36, 12345, lobby=['DIFFICULTY=5'])
        with self.assertRaisesRegex(ValueError, 'lobby'):
            runner.verify_game(log, 18, 36, 12345, lobby=['STARTING_RESOURCES=7'])
        log.write_text(tail)
        with self.assertRaisesRegex(ValueError, 'lobby'):
            runner.verify_game(log, 18, 36, 12345, lobby=['DIFFICULTY=0'])
        self.assertEqual(runner.verify_game(log, 18, 36, 12345, lobby=['PLAYERS=2'])['lobby_read'], {})

    def test_a_full_start_with_a_later_window_is_refused_with_the_remedy(self):
        # Loop 3933: `live_session.stage` bounds `--dump-all-start` to log
        # window 0 2, and run1516's first launch died on a later window
        # with a traceback and no receipt; a start dump beside a later
        # window is `--detail start:…` (run1515's line).
        why = runner.refused_full_start(True, (605, 1200))
        self.assertIn('--detail start:', why)
        self.assertIn('0 2', why)
        self.assertIn('3933', why)
        self.assertIsNone(runner.refused_full_start(True, (0, 2)))
        self.assertIsNone(runner.refused_full_start(True, None))
        self.assertIsNone(runner.refused_full_start(False, (605, 1200)))

    def test_a_playback_takes_dumpall_lines_and_nothing_else(self):
        # Item 4088: the recording owns the lobby and the orders, so a
        # command file beside it holds `@dumpall` lines only — run 1562's
        # packet and its windowed record are a pair through one.
        self.assertIsNone(runner.refused_playback_cmd_file(None))
        f = self.root / 'dumpall.cmd'
        f.write_text('# the packet frame\n91 @dumpall\n\n')
        self.assertIsNone(runner.refused_playback_cmd_file(f))
        f.write_text('91 @dumpall\n95 !ai off\n')
        why = runner.refused_playback_cmd_file(f)
        self.assertIn('@dumpall', why)
        self.assertIn('!ai off', why)
        f.write_text('91 @dumpallx\n')
        self.assertIsNotNone(runner.refused_playback_cmd_file(f))

    def test_a_stall_is_no_gamelog_at_all(self):
        # Parked 762: the two stalls on record had no gamelog.txt; a game
        # past the device has bytes there and is the timeout's to judge.
        log=self.root/'gamelog.txt'
        self.assertTrue(runner.stalled_before_frame_zero(log))
        log.write_text('')
        self.assertTrue(runner.stalled_before_frame_zero(log))
        log.write_text(' MAP_STYLE 18\n')
        self.assertFalse(runner.stalled_before_frame_zero(log))

    def test_a_second_stall_gives_up_instead_of_waiting_out_the_timeout(self):
        # Parked 1469: run584's relaunch sat 48 minutes behind a permission
        # prompt; the stall rule relaunched once and then only the timeout
        # ended it. The verdict is pure: within the stall window nothing,
        # then one relaunch, then a give-up, and never a third.
        report={}
        self.assertIsNone(runner.stall_verdict(report,100,300,True))
        self.assertIsNone(runner.stall_verdict(report,400,300,False))
        self.assertIsNone(runner.stall_verdict(report,400,0,True))
        self.assertEqual(runner.stall_verdict(report,400,300,True),'relaunch')
        report['relaunched_after_seconds']=400
        self.assertIsNone(runner.stall_verdict(report,100,300,True))
        self.assertEqual(runner.stall_verdict(report,300,300,True),'give_up')
        report['stalled_twice_after_seconds']=300
        self.assertIsNone(runner.stall_verdict(report,900,300,True))

    def test_a_closing_before_the_endpoint_is_accepted_only_when_allowed(self):
        # run676's game ended itself at 4340 of 24000 (parked 1551): the
        # closing block sits at the last frame plus one, not at the endpoint.
        log=Path(self.root)/"gamelog.txt"
        log.write_text(' MAP_STYLE 7\nBEGIN FRAME 4340\nBEGIN FRAME 4341\n GameInfo closing\n')
        with self.assertRaises(ValueError):runner.verify_game(log,7,24000)
        got=runner.verify_game(log,7,24000,allow_early_end=True)
        self.assertEqual((got['closing_frame'],got['ended_early']),(4341,True))
        # A closing past the endpoint is no early end.
        log.write_text(' MAP_STYLE 7\nBEGIN FRAME 37\n GameInfo closing\n')
        with self.assertRaises(ValueError):runner.verify_game(log,7,35,allow_early_end=True)
        self.assertEqual(runner.verify_game(log,7,36,allow_early_end=True)['ended_early'],False)

    def test_a_groups_capture_must_print_groupdata(self):
        # Parked 735: run210, run215 and run223 asked for `GROUPS` and two
        # of them printed no `GROUPDATA` block, silently; the pool is what
        # the chapter was captured for.
        log=self.root/'game.log'
        log.write_text(' MAP_STYLE 18\nBEGIN FRAME 37\n GameInfo closing\n')
        self.assertEqual(runner.verify_game(log,18,36,detail=['end:GUYS=4'])['groupdata_blocks'],0)
        with self.assertRaises(ValueError):runner.verify_game(log,18,36,detail=['end:GUYS=4,GROUPS=1'])
        log.write_text(' MAP_STYLE 18\nBEGIN FRAME 36\n  BEGIN GROUPDATA\n  END GROUPDATA\nBEGIN FRAME 37\n GameInfo closing\n')
        self.assertEqual(runner.verify_game(log,18,36,detail=['end:GROUPS=1'])['groupdata_blocks'],1)
        # A level of zero asks for nothing.
        log.write_text(' MAP_STYLE 18\nBEGIN FRAME 37\n GameInfo closing\n')
        self.assertEqual(runner.verify_game(log,18,36,detail=['end:GROUPS=0'])['groupdata_blocks'],0)

    def test_groups_with_deaths_at_one_detail_is_refused_before_the_launch(self):
        # Parked 1885 and 1931: run791's first two takes died in the
        # verifier because `GROUPS=1` beside `DEATHS=1` at one section
        # prints no GROUPDATA; the pairing is refused before anything is
        # staged, and the refusal names the parked row.
        self.assertIsNone(runner.refused_detail(None))
        self.assertIsNone(runner.refused_detail(['end:GUYS=4,GROUPS=1']))
        self.assertIsNone(runner.refused_detail(['end:GROUPS=1','start:DEATHS=1']))
        self.assertIsNone(runner.refused_detail(['end:GROUPS=0,DEATHS=1']))
        why=runner.refused_detail(['end:GUYS=4,GROUPS=1,DEATHS=1'])
        self.assertIn('1885',why)
        self.assertIn('GROUPS',why)
        self.assertIn('DEATHS',why)

    def test_a_long_window_with_no_detail_is_refused_before_the_launch(self):
        # Loop 2199 (2107's line): run830 was the long with no `--detail`,
        # so the runner staged the default `end:UNITS=3` on every frame — 37
        # minutes, 717 MB — and the walker could not stand on it; run831
        # became the long. A window of a thousand frames or more names its
        # detail or is refused, naming the long's own line.
        self.assertIsNone(runner.refused_window(None, None))
        self.assertIsNone(runner.refused_window([2283, 2539], None))
        self.assertIsNone(runner.refused_window([0, 24001], ['end:MISC']))
        why = runner.refused_window([0, 24001], None)
        self.assertIn('2199', why)
        self.assertIn('--detail', why)
        self.assertIn('run830', why)

    def test_a_recording_s_state_take_is_fast_and_everything_else_is_real(self):
        # DECISIONS 189 §1: the default is fast only for a recording whose
        # defines are a state take's own; a define outside them, no recording
        # or no checksums leaves the take as every take to run2489 ran.
        rcx = Path('/r/game.rcx')
        fast = ['RON_FAST_PLAYBACK', 'RON_FAST_PLAYBACK_NO_SCENE']
        self.assertEqual(runner.paced(None, rcx, ['RON_CHECKSUMS'], None),
                         ('fast', ['RON_CHECKSUMS'] + fast, [1, 0]))
        ranges = ['RON_CHECKSUMS', 'RON_RANGES', 'RNG_MASK=0xfff', 'RNG_FROM=7373', 'RON_IGNORE_BROKEN_REPLAY']
        self.assertEqual(runner.paced(None, rcx, ranges, [0, 24000]), ('fast', ranges + fast, [0, 24000]))
        for defs in (None, [], ['RON_RANGES'], ['RON_CHECKSUMS', 'RON_CARD_PROBE'], ['RON_CHECKSUMS', 'RON_HIDE_SCENE']):
            self.assertEqual(runner.paced(None, rcx, defs, None), ('real', list(defs or []), None), defs)
        self.assertEqual(runner.paced(None, None, ['RON_CHECKSUMS'], None), ('real', ['RON_CHECKSUMS'], None))
        self.assertEqual(runner.paced('real', rcx, ['RON_CHECKSUMS'], None), ('real', ['RON_CHECKSUMS'], None))
        # Named, it is fast beside any define, and the scene's two hides never meet.
        self.assertEqual(runner.paced('fast', rcx, ['RON_CHECKSUMS', 'RON_HIDE_SCENE'], None),
                         ('fast', ['RON_CHECKSUMS', 'RON_HIDE_SCENE', 'RON_FAST_PLAYBACK'], [1, 0]))
        self.assertEqual(runner.paced('fast', rcx, ['RON_FAST_PLAYBACK'], None),
                         ('fast', fast, [1, 0]))
        with self.assertRaises(ValueError):
            runner.paced('fast', None, ['RON_CHECKSUMS'], None)

    def test_a_frame_define_without_its_plan_is_refused_before_the_lane(self):
        # Parked 2006, Loop 2054: run810's first take died in the tracer
        # build — `RON_STATE_FRAME` without `RON_STATE_PLAN` — after the lane
        # was taken. Refused up front, naming the parked row and the fix.
        self.assertIsNone(runner.refused_tracer_defs(None))
        self.assertIsNone(runner.refused_tracer_defs([]))
        self.assertIsNone(runner.refused_tracer_defs(['RON_AUTOSTART=1']))
        self.assertIsNone(runner.refused_tracer_defs(['RON_STATE_FRAME=3631','RON_STATE_PLAN="/p/plan.h"']))
        why=runner.refused_tracer_defs(['RON_AUTOSTART=1','RON_STATE_FRAME=3631'])
        self.assertIn('2006',why)
        self.assertIn('RON_STATE_PLAN',why)

    def test_a_ranges_take_is_refused_when_its_raw_record_would_leave_the_disk_low(self):
        # DECISIONS 159: the record is written raw while the game plays,
        # about 1.2 GB a thousand frames, and filing leaves a seventh of
        # it. The floor is the peak above the disk tool's low mark, read
        # before the lane is taken; no other take is asked anything.
        ranges=['RON_CHECKSUMS','RON_RANGES','RNG_MASK=0xffbu']
        self.assertIsNone(runner.refused_ranges_disk(None,12000,1))
        self.assertIsNone(runner.refused_ranges_disk(['RON_CHECKSUMS'],12000,1))
        self.assertEqual(runner.ranges_peak_gb(12000),15)
        self.assertEqual(runner.ranges_peak_gb(6000),8)
        self.assertEqual(runner.ranges_peak_gb(None),runner.ranges_peak_gb(runner.RANGES_FRAMES_UNBOUNDED))
        self.assertIsNone(runner.refused_ranges_disk(ranges,12000,45))
        self.assertIsNone(runner.refused_ranges_disk(ranges,6000,38))
        why=runner.refused_ranges_disk(ranges,12000,44)
        self.assertIn('44 GB free',why)
        self.assertIn('45',why)
        self.assertIn('15 GB',why)
        self.assertIsNotNone(runner.refused_ranges_disk(ranges,None,55))
        self.assertIsNone(runner.refused_ranges_disk(ranges,None,56))

    def test_a_ranges_take_of_units_and_groups_is_sized_by_its_mask(self):
        # Item 5005: run1969 (units and groups) wrote 1.40 GB to 5,600 and
        # run1971 (units) 2.40 GB to 9,611; the whole-record rate asked 12.
        # A mask naming any line not measured is sized as the whole.
        self.assertEqual(runner.ranges_mask(['RON_RANGES','RNG_MASK=0x21u']),0x21)
        self.assertIsNone(runner.ranges_mask(['RON_RANGES']))
        self.assertEqual(runner.ranges_peak_gb(13242,0x21),6)
        self.assertEqual(runner.ranges_peak_gb(9611,0x01),3)
        self.assertEqual(runner.ranges_peak_gb(13242,0x81),runner.ranges_peak_gb(13242))
        self.assertEqual(runner.ranges_peak_gb(13242,0xfff),runner.ranges_peak_gb(13242))
        self.assertIsNone(runner.refused_ranges_disk(['RON_RANGES','RNG_MASK=0x21'],13242,39))
        self.assertIsNotNone(runner.refused_ranges_disk(['RON_RANGES','RNG_MASK=0xa1'],13242,39))
        # Item 5017: run1970 (units and guys) wrote 1.89 GB to 6,494; guys 1.
        self.assertEqual(runner.ranges_peak_gb(6494,0x41),3)
        self.assertIsNone(runner.refused_ranges_disk(['RON_RANGES','RNG_MASK=0x41'],4559,32))

    def test_a_ranges_take_from_a_start_frame_is_sized_by_its_window(self):
        # DECISIONS 173 §4: `RNG_FROM` writes no set before its frame, so a
        # take of the 250 states past a word on 7,683 is a gigabyte where
        # the whole record to that frame is ten, and no disk a tranche
        # stands on refuses it.
        window=['RON_CHECKSUMS','RON_RANGES','RNG_MASK=0xfffu','RNG_FROM=7679']
        self.assertEqual(runner.ranges_from(window),7679)
        self.assertEqual(runner.ranges_from(['RON_RANGES']),0)
        self.assertEqual(runner.ranges_peak_gb(7933,0xfff),10)
        self.assertEqual(runner.ranges_peak_gb(7933,0xfff,7679),1)
        self.assertIsNotNone(runner.refused_ranges_disk(window[:3],7933,39))
        self.assertIsNone(runner.refused_ranges_disk(window,7933,31))
        self.assertIsNotNone(runner.refused_ranges_disk(window,7933,30))

    def test_a_take_that_exits_with_no_gamelog_is_retaken_once(self):
        # Parked 1987: run801's first take died on a Wine page fault before
        # frame 0, with no gamelog.txt, and the retake was by hand under
        # parked 1150's rule. One retake, never a second.
        report={}
        self.assertIsNone(runner.exit_verdict(report,False))
        self.assertEqual(runner.exit_verdict(report,True),'retake')
        report['retaken_after_exit_seconds']=12.0
        self.assertIsNone(runner.exit_verdict(report,True))

    # Loop 3741: the tail of run1419's first take (`wine-stalled.log`, pool
    # lane 1, 2026-10-28) — the fault came first and `winedbg` waited, so
    # the take sat silent until the stall rule spent its one relaunch on it.
    RUN1419_FAULT = (
        '[mvk-info] Created VkInstance for Vulkan version 1.0.334, as requested by app, '
        'with the following 3 Vulkan extensions enabled:\n'
        '\tVK_KHR_get_physical_device_properties2 v2\n'
        'wine: Unhandled page fault on read access to 00004ECD at address 7BF21139 (thread 0114), '
        'starting debugger...\n'
        '0148:fixme:thread:get_thread_times not implemented on this platform\n')
    # run1153's first take (`wine-died.log`): the same fault, and the game exited 41.
    RUN1153_FAULT = (
        '[mvk-info] Destroying VkInstance for Vulkan version 1.1.334 with 6 Vulkan extensions enabled.\n'
        'wine: Unhandled page fault on read access to 00004ECD at address 7BF21139 (thread 0134), '
        'starting debugger...\n'
        '0154:fixme:thread:get_thread_times not implemented on this platform\n')
    # A take past the device: DXVK's banner and nothing else.
    CLEAN = ('info:  Game: riseofnations_trace.exe\n'
             'info:  DXVK: v1.10.3-20230507-async (macOS)\n'
             'info:  Enabled instance extensions:\n')

    def test_the_wow64cpu_page_fault_is_matched_in_the_wine_log(self):
        # Loop 3741: `docs/RUNS.md` names `7BF21139` about fifteen times since
        # run1031, and run659's take once at `7BF2123D` — wow64cpu's two bop
        # entries (ORACLE, "What `7BF21139` actually is").
        log=self.root/'wine.log'
        self.assertIsNone(runner.page_fault_line(log),'no file, no fault')
        log.write_text(self.CLEAN)
        self.assertIsNone(runner.page_fault_line(log))
        log.write_text(self.RUN1419_FAULT)
        self.assertEqual(runner.page_fault_line(log),
                         'wine: Unhandled page fault on read access to 00004ECD at address 7BF21139 '
                         '(thread 0114), starting debugger...')
        log.write_text(self.RUN1153_FAULT)
        self.assertIn('7BF21139',runner.page_fault_line(log))
        log.write_text('wine: Unhandled page fault on read access to 00004DC9 at address 7BF2123D (thread 0170), '
                       'starting debugger...\n')
        self.assertIn('7BF2123D',runner.page_fault_line(log))
        # Another module's fault is not this one, and is not relaunched for.
        log.write_text('wine: Unhandled page fault on read access to 00000000 at address 0040F00D (thread 0114)\n')
        self.assertIsNone(runner.page_fault_line(log))

    def test_a_page_fault_has_two_relaunches_of_its_own_apart_from_the_stall(self):
        # Loop 3741 (run1419): the fault and the DXVK stall shared one
        # relaunch, so a fault followed by a stall had none left.
        report={}
        self.assertIsNone(runner.fault_verdict(report,None,True),'no fault')
        self.assertIsNone(runner.fault_verdict(report,'wine: Unhandled page fault',False),'a game past frame 0 is the verifier\'s')
        self.assertEqual(runner.fault_verdict(report,'wine: Unhandled page fault',True),'relaunch')
        report['relaunches']=[{'reason':'page_fault'},{'reason':'stall'}]
        report['relaunched_after_seconds']=300.0
        self.assertEqual(runner.fault_verdict(report,'wine: Unhandled page fault',True),'relaunch',
                         'the stall\'s relaunch is not the fault\'s')
        report['relaunches'].append({'reason':'page_fault'})
        self.assertEqual(runner.fault_verdict(report,'wine: Unhandled page fault',True),'give_up')
        self.assertEqual(runner.PAGE_FAULT_RELAUNCHES,2)
        # And a fault's relaunch leaves the stall's one standing.
        self.assertEqual(runner.stall_verdict({'relaunches':[{'reason':'page_fault'}]*2},400,300,True),'relaunch')

    def test_wineserver_k_runs_on_the_lanes_prefix_between_tries(self):
        # Loop 3741: run1153's retake beside its faulted first take exited 5
        # in 1.35 s; a wedged server is not inherited by the next try.
        calls=[]
        def run(command,**kwargs):
            calls.append((command,kwargs.get('env',{}).get('WINEPREFIX')))
            return SimpleNamespace(returncode=0,stdout='',stderr='')
        self.assertEqual(runner.wineserver_kill('/h/wine-ron-2',run=run),0)
        (command,prefix),=calls
        self.assertEqual(command[1:],['-k'])
        self.assertEqual(Path(command[0]),Path(os.environ['RON_WINE_BIN']).parent/'wineserver')
        self.assertEqual(prefix,'/h/wine-ron-2')
        def missing(command,**kwargs):
            raise FileNotFoundError(command[0])
        self.assertIsNone(runner.wineserver_kill('/h/wine-ron-2',run=missing),'a missing server never fails the take')

    def fake_takes(self,output,takes):
        """A `Popen` that starts the next of `takes` — `('fault', None)` a
        fault that waits in winedbg, `('fault', 41)` one that exits,
        `('silent', None)` a stall, `('exit', 0)` a game that wrote a
        gamelog, `('play', [1, 2])` one whose trace writes those frames, one
        a poll, and then nothing — writing that take's `wine.log` as it launches."""
        test=self
        pending=list(takes)
        class Game:
            pid=0
            returncode=-9
            def __init__(self,kind,code):
                self.kind,self.code,self.killed=kind,code,False
                self.frames=[]
                if kind=='play':
                    self.frames,self.code=list(code),None
                    (output/'gamelog.txt').write_text('FRAME 0\n')
                    (output/'rontrace.log').write_bytes(bytes(32))
                (output/'wine.log').write_text(test.RUN1419_FAULT if kind=='fault' else test.CLEAN)
                if kind=='exit':(output/'gamelog.txt').write_text('FRAME 0\n')
            def wait(self,timeout=None):
                if self.killed:return -9
                if self.frames:
                    f=self.frames.pop(0)
                    with (output/'rontrace.log').open('ab') as t:t.write(struct.pack('<8I',2,f,0,0,0,0,0,f))
                if self.code is None:raise subprocess.TimeoutExpired('game',timeout)
                return self.code
            def poll(self):return None if self.code is None and not self.killed else self.code
        games=[]
        def popen(*a,**k):
            games.append(Game(*pending.pop(0)));return games[-1]
        def killpg(pid,sig):
            for g in games:g.killed=True
        return popen,killpg

    def run_takes(self,takes,display=None,stall_probe=None,on_killpg=None,**more):
        output=self.root/'faults';output.mkdir()
        args=SimpleNamespace(install=self.root,profile=self.root,end_frame=36,seed=12345,timeout=100000,
                             stall_seconds=300,**more)
        popen,base_killpg=self.fake_takes(output,takes)
        def killpg(pid,sig):
            if on_killpg:on_killpg(pid,sig)
            return base_killpg(pid,sig)
        killed=[]
        def wineserver(command,**kwargs):
            killed.append((command[-1],kwargs['env']['WINEPREFIX']))
            return SimpleNamespace(returncode=0,stdout='',stderr='')
        clock=iter(range(10**6))
        with patch.object(runner.live_session,'require_closed'), \
             patch.object(runner.live_session,'stage'), \
             patch.object(runner,'set_map'),patch.object(runner,'mute'), \
             patch.object(runner,'set_lobby'),patch.object(runner,'set_ai_tribe'), \
             patch.object(runner.live_session,'key',return_value=''), \
             patch.object(runner,'sha',return_value=''), \
             patch.object(runner.subprocess,'run'), \
             patch.object(runner.subprocess,'Popen',side_effect=popen), \
             patch.object(runner.os,'killpg',side_effect=killpg), \
             patch.object(runner.time,'monotonic',side_effect=lambda:float(next(clock))), \
             patch.object(runner.live_session,'restore'), \
             patch.object(runner,'verify_restored',return_value=5), \
             patch.dict(runner.HELD,{'lane':2,'prefix':str(self.root/'wine-ron-2')}):
            (self.root/'rise.ini').write_text('Seed (0 for random)=1\n')
            (self.root/'rise2.ini').write_text('StartReveal=1\n')
            # The display's and stall probe's readers are the test's: none reads the live host.
            display=display or (lambda:{'display':'on','last_display_event':None,'prevent_display_sleep':1,
                                        'display_sleep_holders':[]})
            stall_probe=stall_probe or (lambda out,tag,pgid:{'pids':[],'sample':None,'lsof':None,'recorded_games':None})
            with self.assertRaises(Exception) as raised:
                runner.capture(args,output,7,run=wineserver,display=display,stall_probe=stall_probe)
        return output,json.loads((output/'receipt.json').read_text()),killed,raised.exception

    # 2026-12-21: pmset's own words for the 13:05 stalls' host, trimmed.
    PMSET_LOG=('2026-12-21 11:33:15 -0500 Notification        \tDisplay is turned on      \t\n'
               '2026-12-21 11:40:02 -0500 Sleep               \tEntering Sleep state due to \'Idle\'\n'
               '2026-12-21 11:50:52 -0500 Notification        \tDisplay is turned off     \t\n'
               '2026-12-21 12:10:00 -0500 Assertions          \tPID 1(launchd) Released Something\n')
    PMSET_ASSERTIONS=('2026-12-21 13:34:43 -0500 \nAssertion status system-wide:\n'
                      '   BackgroundTask                 0\n   UserIsActive                   1\n'
                      '   PreventUserIdleDisplaySleep    0\n   PreventUserIdleSystemSleep     1\n'
                      'Listed by owning process:\n'
                      '   pid 356(powerd): [0x0000165600018b25] 00:03:34 PreventUserIdleSystemSleep named: '
                      '"Powerd - Prevent sleep while display is on"  \n')

    def pmset(self,log=None,assertions=None):
        calls=[]
        def run(command,**kwargs):
            calls.append(command)
            if command[-1]=='log':
                if isinstance(log,Exception):raise log
                return SimpleNamespace(returncode=0,stdout=self.PMSET_LOG if log is None else log,stderr='')
            if isinstance(assertions,Exception):raise assertions
            return SimpleNamespace(returncode=0,stdout=self.PMSET_ASSERTIONS if assertions is None else assertions,
                                   stderr='')
        return run,calls

    def test_the_display_state_is_pmsets_last_display_event_and_its_assertion(self):
        # 2026-12-21: the captures stalled before frame 0 while the display
        # slept, and ran when it woke. The reading is pmset's, by its
        # absolute path, never the live host's in a test.
        run,calls=self.pmset()
        state=runner.display_state(run=run)
        self.assertEqual([c[0] for c in calls],['/usr/bin/pmset']*2)
        self.assertEqual(state['display'],'off')
        self.assertIn('11:50:52',state['last_display_event'])
        self.assertEqual(state['prevent_display_sleep'],0)
        self.assertEqual(state['display_sleep_holders'],[])
        held=self.PMSET_ASSERTIONS.replace('PreventUserIdleDisplaySleep    0','PreventUserIdleDisplaySleep    1')+(
            '   pid 34240(caffeinate): [0x0000165b00058b2e] 00:03:29 PreventUserIdleDisplaySleep named: '
            '"caffeinate command-line tool"  \n\tDetails: caffeinate asserting for 2400 secs\n')
        run,_=self.pmset(log=self.PMSET_LOG+'2026-12-21 13:31:08 -0500 Notification \tDisplay is turned on \t\n',
                         assertions=held)
        state=runner.display_state(run=run)
        self.assertEqual((state['display'],state['prevent_display_sleep']),('on',1))
        self.assertEqual(len(state['display_sleep_holders']),1)
        self.assertIn('pid 34240(caffeinate)',state['display_sleep_holders'][0])

    def test_a_display_reading_that_fails_is_recorded_and_never_raised(self):
        run,_=self.pmset(log=subprocess.TimeoutExpired('pmset',60),assertions=FileNotFoundError('/usr/bin/pmset'))
        state=runner.display_state(run=run)
        self.assertIsNone(state['display'])
        self.assertIn('TimeoutExpired',state['log_error'])
        self.assertIn('FileNotFoundError',state['assertions_error'])
        self.assertIn('unread',runner.display_phrase(state))

    def test_a_second_stall_names_what_the_display_was_doing(self):
        # The 13:05 stalls' sentence said "a permission prompt or a dead
        # device" and nothing of the display, which was asleep throughout.
        run,_=self.pmset()
        output,receipt,_,exc=self.run_takes([('silent',None),('silent',None)],
                                            display=lambda:runner.display_state(run=run))
        self.assertIn('stalled before frame 0 twice',str(exc))
        self.assertIn('the display was off',str(exc))
        self.assertIn('11:50:52',str(exc))
        self.assertIn('no PreventUserIdleDisplaySleep',str(exc))
        self.assertEqual(receipt['display_at_give_up']['display'],'off')
        self.assertEqual(receipt['relaunches'][0]['display']['display'],'off','the first stall reads it too')
        self.assertIn('the display was off',receipt['error'])

    def test_a_display_reader_that_raises_leaves_the_stall_verdict_alone(self):
        def broken():raise RuntimeError('no pmset here')
        output,receipt,_,exc=self.run_takes([('silent',None),('silent',None)],display=broken)
        self.assertIn('stalled before frame 0 twice',str(exc))
        self.assertIn('a permission prompt or a dead device',str(exc))
        self.assertEqual([r['reason'] for r in receipt['relaunches']],['stall'])
        self.assertIn('RuntimeError',receipt['display_at_give_up']['error'])

    @staticmethod
    def wine_ps(out_dir, game=31719, pgid=31510):
        """`ps -axo pid=,pgid=,command=` beside a running take, in the forms
        the pass's reader read off run2877 (2026-12-22, second): the runner's
        own `zsh -c` with the launch line, Wine's `start.exe` with the unix
        path, and the game under its `Z:` path. The paths are the test's, and
        the group and the two launchers' arguments are `LAUNCH`'s and Wine's
        as read, not copied whole from that host."""
        exe = str(Path(out_dir) / 'riseofnations_trace.exe')
        launch = runner.LAUNCH.replace('\n', '\\012')
        return (f'31510 {pgid} zsh -c {launch} unattended /repo/tools/gamelog/winelaunch.sh '
                f'{out_dir}/wine.log {exe} -automation +skipIntro\n'
                f'31515 {pgid} C:\\windows\\system32\\start.exe /exec {exe} -automation +skipIntro\n'
                f'{game} {pgid} {runner.wine_path(exe)} -automation +skipIntro\n')

    def pids_of(self, listing, pgid=31510):
        run = lambda cmd, **kwargs: SimpleNamespace(returncode=0, stdout=listing, stderr='')
        return runner.stalled_game_pids(self.root / 'faults', pgid=pgid, run=run)

    def test_the_game_is_picked_and_neither_its_shell_nor_wine_s_launcher(self):
        # Reader E's E1: the unix path is the two launchers'; the game's own
        # line carries `Z:\\...`, and `[31510, 31515]` was sampled for it.
        listing = self.wine_ps(self.root / 'faults')
        self.assertEqual(self.pids_of(listing), [31719])
        # The same with the game in a group of its own.
        self.assertEqual(self.pids_of(listing.replace('31719 31510', '31719 31719')), [31719])
        # Every match is the take's.
        twice = listing + listing.splitlines()[2].replace('31719', '31720', 1) + '\n'
        self.assertEqual(self.pids_of(twice), [31719, 31720])
        # With no game line, the launchers are not it.
        self.assertEqual(self.pids_of(''.join(listing.splitlines(True)[:2])), [])

    # `ps axww -o pid,command` of run2880's launch, whole (item 5554's journal,
    # 2026-12-23). One pid goes through three names, so no two of the first
    # three stand in one listing; `start.exe`'s line is short of the last
    # argument, and the game's own ends in a space.
    RUN2880 = '/Users/rf-studio/ron-golden/run2880/map-7'
    RUN2880_LAUNCHER = (
        '/Applications/Wine Stable.app/Contents/Resources/wine/bin/wine '
        '/Users/rf-studio/ron-golden/run2880/map-7/riseofnations_trace.exe -automation +skipIntro',
        '/Applications/Wine Stable.app/Contents/Resources/wine/lib/wine/x86_64-unix/wine '
        '/Users/rf-studio/ron-golden/run2880/map-7/riseofnations_trace.exe -automation +skipIntro',
        'start.exe /exec /Users/rf-studio/ron-golden/run2880/map-7/riseofnations_trace.exe -automation',
    )
    RUN2880_GAME = ('Z:\\Users\\rf-studio\\ron-golden\\run2880\\map-7\\riseofnations_trace.exe '
                    '-automation +skipIntro ')

    def test_the_literal_lines_of_a_launch_choose_the_game_and_never_its_launcher(self):
        def chosen(*rows):
            listing = ''.join(f'{pid:>5} {pgid} {command}\n' for pid, pgid, command in rows)
            run = lambda cmd, **kwargs: SimpleNamespace(returncode=0, stdout=listing, stderr='')
            return runner.stalled_game_pids(self.RUN2880, pgid=1800, run=run)

        game = (2023, 2023, self.RUN2880_GAME)
        for name in self.RUN2880_LAUNCHER:
            for group in (1800, 1867):
                with self.subTest(name=name[-60:], group=group):
                    launcher = (1867, group, name)
                    self.assertEqual(chosen(launcher, game), [2023])
                    self.assertEqual(chosen(game, launcher), [2023])
        # Before the game's own process is there, `start.exe` is not it.
        self.assertEqual(chosen((1867, 1800, self.RUN2880_LAUNCHER[2])), [])

    def test_another_lane_s_game_is_never_this_take_s_stall(self):
        # E4: `sample` suspends what it reads, and that game is healthy.
        other = self.wine_ps('/tmp/another-lane/map-3', game=777, pgid=700).splitlines()[2] + '\n'
        self.assertEqual(self.pids_of(other), [])
        self.assertEqual(self.pids_of(other + self.wine_ps(self.root / 'faults')), [31719])

    def test_a_child_that_outlives_its_kill_does_not_hold_the_probe(self):
        # E4: `subprocess.run` waits without limit after the timeout's kill.
        waits = []

        class Held:
            returncode = None
            stdout = stderr = stdin = None
            def __init__(self, command, **kwargs):
                self.args = command
            def __enter__(self):
                return self
            def __exit__(self, *exc):
                self.wait()
            def communicate(self, input=None, timeout=None):
                raise subprocess.TimeoutExpired(self.args, timeout)
            def poll(self):
                return None
            def kill(self):
                pass
            def wait(self, timeout=None):
                waits.append(timeout)
                if timeout is None:
                    raise AssertionError('an unbounded wait on a child held in the kernel')
                raise subprocess.TimeoutExpired(self.args, timeout)

        with patch.object(runner.subprocess, 'Popen', Held):
            probe = runner.sample_stalled_game(self.root, 'stall-1', pgid=31510, recorded_games=self.root)
        self.assertTrue(probe['recorded_games']['timed_out'])
        self.assertTrue(waits and None not in waits, waits)

    def test_a_stalled_game_is_sampled_before_relaunch_and_before_give_up(self):
        # DECISIONS 209 §1; docs/ORACLE.md "A stall before the window":
        # before killing a stalled game, sample <pid> 5, lsof -p <pid> and
        # list the recorded games folder with a 5 s limit, each to a file in
        # the take's dir named in the receipt.
        events = []
        rec_dir = self.root / 'Recorded Games'
        rec_dir.mkdir()

        def fake_run(cmd, **kwargs):
            events.append(('cmd', list(cmd), kwargs.get('timeout')))
            if cmd[0] == '/bin/ps':
                out_dir = self.root / 'faults'
                return SimpleNamespace(
                    returncode=0,
                    stdout=self.wine_ps(out_dir),
                    stderr='',
                )
            if cmd[0] == '/usr/bin/sample':
                idx = cmd.index('-file')
                Path(cmd[idx + 1]).write_text('Call graph:\n  31719 Thread_1\n')
                return SimpleNamespace(returncode=0, stdout='', stderr='')
            if cmd[0] == '/usr/sbin/lsof':
                return SimpleNamespace(returncode=0, stdout='COMMAND PID FD NAME\nwine 31719 3r steam_output.txt\n', stderr='')
            if cmd[0] == '/bin/ls':
                return SimpleNamespace(returncode=0, stdout='total 0\ngame1.rcx\n', stderr='')
            return SimpleNamespace(returncode=0, stdout='', stderr='')

        def probe(out, tag, pgid):
            events.append(('probe', tag, pgid))
            return runner.sample_stalled_game(out, tag, pgid=pgid, recorded_games=rec_dir, run=fake_run)

        def record_kill(pid, sig):
            events.append(('killpg', pid, sig))

        output, receipt, _, exc = self.run_takes(
            [('silent', None), ('silent', None)],
            stall_probe=probe,
            on_killpg=record_kill,
        )
        self.assertIn('stalled before frame 0 twice', str(exc))
        # Each stall probe must run BEFORE killpg ends that stalled game.
        probe_tags = [e for e in events if e[0] in ('probe', 'killpg')]
        self.assertEqual([e[0] for e in probe_tags[:4]], ['probe', 'killpg', 'probe', 'killpg'])
        self.assertEqual([e[1] for e in probe_tags if e[0] == 'probe'], ['stall-1', 'stall-2'])
        # Exact commands and 5-second limit on the recorded games listing.
        cmds = [(c, t) for kind, c, t in events if kind == 'cmd']
        sample_cmds = [(c, t) for c, t in cmds if c[0] == '/usr/bin/sample']
        lsof_cmds = [(c, t) for c, t in cmds if c[0] == '/usr/sbin/lsof']
        ls_cmds = [(c, t) for c, t in cmds if c[0] == '/bin/ls']
        self.assertEqual(len(sample_cmds), 2)
        self.assertEqual(sample_cmds[0][0][:3], ['/usr/bin/sample', '31719', '5'])
        self.assertEqual(len(lsof_cmds), 2)
        self.assertEqual(lsof_cmds[0][0], ['/usr/sbin/lsof', '-p', '31719'])
        self.assertEqual(len(ls_cmds), 2)
        self.assertEqual(ls_cmds[0][0], ['/bin/ls', '-la', str(rec_dir)])
        self.assertEqual(ls_cmds[0][1], 5)
        # Files exist in the take's directory and are named in the receipt.
        p1 = receipt['relaunches'][0]['stall_probe']
        p2 = receipt['stall_probe_at_give_up']
        for tag, p in (('stall-1', p1), ('stall-2', p2)):
            self.assertEqual(p['pids'], [31719])
            self.assertEqual([s['file'] for s in p['sample']], [f'{tag}-sample-31719.txt'])
            self.assertEqual(p['lsof']['file'], f'{tag}-lsof.txt')
            self.assertEqual(p['recorded_games']['file'], f'{tag}-recorded-games.txt')
            self.assertFalse(p['recorded_games']['timed_out'])
            for named in (*p['sample'], p['lsof'], p['recorded_games']):
                f = output / named['file']
                self.assertTrue(f.is_file(), f)
                self.assertGreater(f.stat().st_size, 0, f)

    def test_a_hanging_recorded_games_listing_times_out_at_five_seconds(self):
        rec_dir = self.root / 'Recorded Games'
        rec_dir.mkdir()

        def fake_run(cmd, **kwargs):
            if cmd[0] == '/bin/ps':
                return SimpleNamespace(returncode=0, stdout=self.wine_ps(self.root / 'faults'), stderr='')
            if cmd[0] == '/usr/bin/sample':
                Path(cmd[cmd.index('-file') + 1]).write_text('sample ok\n')
                return SimpleNamespace(returncode=0, stdout='', stderr='')
            if cmd[0] == '/usr/sbin/lsof':
                return SimpleNamespace(returncode=0, stdout='lsof ok\n', stderr='')
            if cmd[0] == '/bin/ls':
                raise subprocess.TimeoutExpired(cmd, kwargs['timeout'])
            return SimpleNamespace(returncode=0, stdout='', stderr='')

        probe = lambda out, tag, pgid: runner.sample_stalled_game(out, tag, pgid=pgid, recorded_games=rec_dir, run=fake_run)
        output, receipt, _, exc = self.run_takes([('silent', None), ('silent', None)], stall_probe=probe)
        p1 = receipt['relaunches'][0]['stall_probe']
        p2 = receipt['stall_probe_at_give_up']
        self.assertTrue(p1['recorded_games']['timed_out'])
        self.assertTrue(p2['recorded_games']['timed_out'])
        self.assertIn('timed out', (output / p1['recorded_games']['file']).read_text().lower())
        self.assertIn('recorded games listing timed out', str(exc))

    def test_a_stall_probe_that_raises_leaves_the_stall_verdict_alone(self):
        def broken(out, tag, pgid):
            raise RuntimeError('no sample here')
        _, receipt, _, exc = self.run_takes([('silent', None), ('silent', None)], stall_probe=broken)
        self.assertIn('stalled before frame 0 twice', str(exc))
        self.assertEqual([r['reason'] for r in receipt['relaunches']], ['stall'])
        self.assertIn('RuntimeError', receipt['relaunches'][0]['stall_probe']['error'])
        self.assertIn('RuntimeError', receipt['stall_probe_at_give_up']['error'])

    def test_run1419s_fault_then_stall_still_has_a_try_left(self):
        # Loop 3741 (lane 3740, run1419): the fault, then a silent stall, and
        # the lane stopped for a person who found no dialog. Now the fault is
        # relaunched at once on its own budget, the stall keeps its one, and
        # every try is preceded by `wineserver -k` on the lane's prefix.
        # The verification after the last take's exit fails here, on purpose.
        output,receipt,killed,_=self.run_takes([('fault',None),('fault',41),('silent',None),('exit',0)])
        self.assertEqual([r['reason'] for r in receipt['relaunches']],['page_fault','page_fault','stall'])
        first,second,stall=receipt['relaunches']
        self.assertLess(first['after_seconds'],60,'relaunched at once, not after the 300 s stall')
        self.assertIn('7BF21139',first['fault'])
        self.assertEqual(second['exit_code'],41)
        self.assertEqual((first['log'],second['log'],stall['log']),('wine-fault-1.log','wine-fault-2.log','wine-stalled.log'))
        for r in receipt['relaunches']:self.assertTrue((output/r['log']).is_file(),r['log'])
        self.assertEqual(receipt['relaunched_on_page_fault_seconds'],[first['after_seconds'],second['after_seconds']])
        self.assertIn('relaunched_after_seconds',receipt)
        self.assertEqual(killed,[('-k',str(self.root/'wine-ron-2'))]*3)
        self.assertEqual(receipt['page_faults'],{'lane':2,'count':2})
        self.assertNotIn('stalled twice',receipt['error'])
        lane_log=(self.root/'wine-ron-2'/'.lane.log')
        self.assertFalse(lane_log.exists(),'no prefix directory here: the lane log is best effort')

    def test_a_clean_take_s_receipt_says_it_relaunched_nothing(self):
        # Loop 3754: `relaunches` arrived by setdefault on a relaunch only,
        # so absent read as zero; now absent means a receipt from before
        # Loop 3741, never a clean take.
        output,receipt,killed,_=self.run_takes([('exit',0)])
        self.assertEqual(receipt['relaunches'],[])
        self.assertEqual(receipt['page_faults'],{'lane':2,'count':0})
        self.assertEqual(killed,[])

    def test_a_third_page_fault_gives_up_and_the_receipt_counts_the_lanes_faults(self):
        (self.root/'wine-ron-2').mkdir()
        output,receipt,killed,exc=self.run_takes([('fault',None),('fault',None),('fault',None)])
        self.assertIn('page fault',str(exc))
        self.assertIn('wine-fault-3.log',str(exc))
        self.assertTrue((output/'wine-fault-3.log').is_file())
        self.assertEqual([r['reason'] for r in receipt['relaunches']],['page_fault','page_fault'])
        self.assertEqual(receipt['page_faults'],{'lane':2,'count':3})
        self.assertEqual(len(killed),3,'the server is killed after the last fault too')
        lines=(self.root/'wine-ron-2'/'.lane.log').read_text().splitlines()
        self.assertEqual([l.split()[2:4] for l in lines],[['page_fault','2']]*3)

    def test_a_staged_line_past_the_end_frame_is_one_line_not_a_traceback(self):
        # Parked 1987 (1988's reach): `--end-frame` below a staged line's
        # frame died with a traceback where a one-line hint saves a take.
        cmd=self.root/'chapter.cmd'
        cmd.write_text('100 !quit\n640 @walk 1\n')
        r=subprocess.run([sys.executable,runner.__file__,'-',str(self.root/'out'),'-',
                          '--end-frame','100','--cmd-file',str(cmd)],capture_output=True,text=True)
        self.assertEqual(r.returncode,2,r.stderr)
        self.assertNotIn('Traceback',r.stderr)
        self.assertIn('640',r.stderr)
        self.assertIn('--end-frame',r.stderr)

    def test_an_hour_s_game_is_no_invalid_frame(self):
        # `tools/against_original.py` asks for a kept game's own close. An
        # unreadable command file refuses each one before any lane is taken.
        def refusal(end):
            return subprocess.run([sys.executable,runner.__file__,'-',str(self.root/'out'),'-','--end-frame',
                                   str(end),'--cmd-file',str(self.root/'none.cmd')],
                                  capture_output=True,text=True).stderr
        self.assertIn('no such command file',refusal(54000))
        self.assertIn('invalid frame',refusal(10**6))

    def test_starting_groups_do_not_satisfy_a_later_window(self):
        log=self.root/'game.log'
        text=(' MAP_STYLE 18\n BEGIN GROUPDATA\n END GROUPDATA\n'
              'BEGIN FRAME 10\nBEGIN FRAME 11\nBEGIN FRAME 37\n GameInfo closing\n')
        log.write_text(text)
        with self.assertRaisesRegex(ValueError,'GROUPDATA'):
            runner.verify_game(log,18,36,detail=['end:GROUPS=1'],log_window=[10,12])
        text=text.replace('BEGIN FRAME 10\n','BEGIN FRAME 10\n BEGIN GROUPDATA\n END GROUPDATA\n')
        log.write_text(text)
        with self.assertRaisesRegex(ValueError,'GROUPDATA'):
            runner.verify_game(log,18,36,detail=['end:GROUPS=1'],log_window=[10,12])
        log.write_text(text.replace('BEGIN FRAME 11\n','BEGIN FRAME 11\n BEGIN GROUPDATA\n END GROUPDATA\n'))
        self.assertEqual(runner.verify_game(log,18,36,detail=['end:GROUPS=1'],
                                           log_window=[10,12])['groupdata_frames'],[10,11])

    def test_one_map_and_the_staged_knobs_reach_the_receipt(self):
        # The golden record is one map, a late window and a command file; the
        # receipt must say what ran, not what the caller typed.
        output=self.root/'one';output.mkdir()
        (output/'rontrace.cmd').write_text('0 !ai off\n2000 !quit\n')
        args=SimpleNamespace(install=self.root,profile=self.root,end_frame=2000,
                             log_window=[1900,2000],detail=['end:BUILDS=7'],
                             cover='cover=0',cmd_file=Path('chapter.cmd'),ffwd_minute=2,stride=4)
        staged={}
        with patch.object(runner.live_session,'require_closed'), \
             patch.object(runner.live_session,'stage',side_effect=lambda a:staged.update(vars(a))), \
             patch.object(runner,'set_map',side_effect=ValueError('stop here')), \
             patch.object(runner.live_session,'restore'), \
             patch.object(runner,'verify_restored',return_value=5):
            with self.assertRaisesRegex(ValueError,'stop here'):runner.capture(args,output,26)
        self.assertEqual(staged['log_window'],[1900,2000])
        self.assertEqual(staged['detail'],['end:BUILDS=7'])
        self.assertEqual(staged['ffwd_minute'],2)
        self.assertEqual(staged['stride'],4)
        # A caller-supplied ffwd minute must not also trip the blanket one.
        self.assertFalse(staged['fast_forward'])
        receipt=json.loads((output/'receipt.json').read_text())
        self.assertEqual(receipt['map_requested'],26)
        self.assertEqual(receipt['staged']['log_window'],[1900,2000])
        self.assertEqual(receipt['staged']['stride'],4)
        self.assertEqual(receipt['staged']['rontrace.cmd'],['0 !ai off','2000 !quit'])

    def test_the_mirror_off_and_the_cursor_pin_are_the_pools_defaults(self):
        # Item 3497 (the steer, on 3484's measure; Loop 3496): a take that
        # names neither runs with AllowLogs_ToConsole=0 and the cursor at
        # 1400,1000; `--console-log 1` and `--cursor none` are the old take.
        ap=runner.parser()
        args=ap.parse_args(['-','out','-'])
        self.assertEqual((args.console_log,args.cursor),(0,'1400,1000'))
        args=ap.parse_args(['-','out','-','--console-log','1','--cursor','none'])
        self.assertEqual((args.console_log,args.cursor),(1,None))
        args=ap.parse_args(['-','out','-','--cursor','10,20'])
        self.assertEqual(args.cursor,'10,20')
        with patch('sys.stderr'),self.assertRaises(SystemExit):
            ap.parse_args(['-','out','-','--cursor','1400 1000'])

    def staged_take(self,name,argv):
        # The runner up to its tracer build, from the parser's own args: what
        # reaches rise.ini, the stage and the receipt.
        output=self.root/name;output.mkdir()
        profile=self.root/(name+'-profile');profile.mkdir()
        # A real profile carries `AutoSaveLoad` (item 3492's `set_rise`).
        (profile/'rise.ini').write_text('Seed (0 for random)=1\r\nAutoSaveLoad=0\r\n'
                                        + ('AllowLogs_ToConsole=7\r\n' if name.endswith('old') else ''))
        # And `StartReveal` in rise2.ini (Loop 3488's `set_rise2`).
        (profile/'rise2.ini').write_text('[RISE OF NATIONS]\nStartReveal=1\n')
        args=runner.parser().parse_args([str(self.root),str(output),str(profile),*argv])
        args.end_frame=36;args.timeout=60
        staged={}
        with patch.object(runner.live_session,'require_closed'), \
             patch.object(runner.live_session,'stage',side_effect=lambda a:staged.update(vars(a))), \
             patch.object(runner,'set_map'),patch.object(runner,'mute'), \
             patch.object(runner,'set_lobby'),patch.object(runner,'set_ai_tribe'), \
             patch.object(runner,'bind_keys'), \
             patch.object(runner.subprocess,'run',side_effect=ValueError('stop at the build')), \
             patch.object(runner.live_session,'restore'), \
             patch.object(runner,'verify_restored',return_value=5):
            with self.assertRaisesRegex(ValueError,'stop at the build'):runner.capture(args,output,14)
        return (staged,(profile/'rise.ini').read_text(),
                json.loads((output/'receipt.json').read_text())['staged'])

    def test_the_default_take_stages_both_and_its_receipt_says_so(self):
        staged,rise,receipt=self.staged_take('new',[])
        self.assertEqual(staged['cursor'],'1400,1000')
        self.assertIn('AllowLogs_ToConsole=0\n',rise)
        self.assertEqual((receipt['console_log'],receipt['cursor']),(0,'1400,1000'))
        # An existing key is rewritten in place, never appended twice.
        staged,rise,receipt=self.staged_take('kept-old',[])
        self.assertEqual(rise.count('AllowLogs_ToConsole='),1)
        self.assertIn('AllowLogs_ToConsole=0',rise)

    def test_a_take_stages_rise2_and_its_receipt_says_so(self):
        # Loop 3488: the receipt's `staged` carries the rise.ini and rise2.ini
        # keys the take wrote, the defaults when no flag names one.
        staged,rise,receipt=self.staged_take('reveal',[])
        self.assertEqual(receipt['rise2'],{'StartReveal':1})
        self.assertEqual(receipt['rise'],{'AutoSaveLoad':0})
        staged,rise,receipt=self.staged_take('noreveal',['--rise2','StartReveal=0'])
        self.assertEqual(receipt['rise2'],{'StartReveal':0})
        self.assertEqual((self.root/'noreveal-profile'/'rise2.ini').read_text(),
                         '[RISE OF NATIONS]\nStartReveal=0\n')

    def test_an_opted_out_take_is_the_old_take_and_its_receipt_says_so(self):
        staged,rise,receipt=self.staged_take('optout',['--console-log','1','--cursor','none'])
        self.assertIsNone(staged['cursor'])
        self.assertIn('AllowLogs_ToConsole=1\n',rise)
        self.assertEqual((receipt['console_log'],receipt['cursor']),(1,None))

    def test_the_receipt_stamps_the_launch_and_the_exit_by_the_wall_clock(self):
        # Item 1568: runs 685 and 686 ran on two lanes at once, and their
        # overlap was read off file mtimes — the receipt had seconds and no
        # instant. The verification after the exit fails here, on purpose.
        output=self.root/'stamped';output.mkdir()
        args=SimpleNamespace(install=self.root,profile=self.root,end_frame=36,seed=12345,timeout=60)
        class Game:
            pid=0
            def wait(self,timeout=None):return 0
            def poll(self):return 0
        with patch.object(runner.live_session,'require_closed'), \
             patch.object(runner.live_session,'stage'), \
             patch.object(runner,'set_map'),patch.object(runner,'mute'), \
             patch.object(runner,'set_lobby'),patch.object(runner,'set_ai_tribe'), \
             patch.object(runner.live_session,'key',return_value=''), \
             patch.object(runner,'sha',return_value=''), \
             patch.object(runner.subprocess,'run'), \
             patch.object(runner.subprocess,'Popen',return_value=Game()), \
             patch.object(runner.live_session,'restore'), \
             patch.object(runner,'verify_restored',return_value=5), \
             patch.dict(runner.HELD,{'lane':2,'prefix':'/h/wine-ron-2'}):
            (self.root/'rise.ini').write_text('Seed (0 for random)=1\n')
            (self.root/'rise2.ini').write_text('StartReveal=1\n')  # a staged profile's (Loop 3488)
            with self.assertRaises(Exception):runner.capture(args,output,7)
        receipt=json.loads((output/'receipt.json').read_text())
        self.assertRegex(receipt['launched_at'],r'^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d[+-]\d{4}$')
        self.assertLessEqual(receipt['launched_at'],receipt['exited_at'])
        # And the lane it ran on (item 1569): no caller names one any more.
        self.assertEqual((receipt['lane'],receipt['lane_prefix']),(2,'/h/wine-ron-2'))

    def test_failure_after_stage_still_restores_and_records(self):
        output=self.root/'output';output.mkdir()
        args=SimpleNamespace(install=self.root,profile=self.root,end_frame=36)
        with patch.object(runner.live_session,'require_closed'), \
             patch.object(runner.live_session,'stage'), \
             patch.object(runner,'set_map',side_effect=ValueError('bad profile')), \
             patch.object(runner.live_session,'restore') as restore, \
             patch.object(runner,'verify_restored',return_value=5):
            with self.assertRaisesRegex(ValueError,'bad profile'):runner.capture(args,output,14)
        restore.assert_called_once_with(output)
        receipt=json.loads((output/'receipt.json').read_text())
        self.assertFalse(receipt['success']);self.assertTrue(receipt['settings_restored'])
        self.assertEqual(receipt['restored_files'],5)

    def test_a_refusal_before_anything_is_written_leaves_no_directory(self):
        # Parked 1108: a window past `!quit` + 1 was refused after the output
        # directory was made, and the relaunch was refused by the directory.
        output=self.root/'run';args=SimpleNamespace(output=output,maps=(14,))
        with patch.object(runner,'capture',side_effect=ValueError('log window')):
            with self.assertRaisesRegex(ValueError,'log window'):runner.capture_all(args)
        self.assertFalse(output.exists())

    def test_a_failure_that_wrote_a_receipt_keeps_its_directory(self):
        output=self.root/'run';args=SimpleNamespace(output=output,maps=(14,))
        def wrote(args,out,style):
            out.mkdir();(out/'receipt.json').write_text('{}');raise ValueError('bad profile')
        with patch.object(runner,'capture',side_effect=wrote):
            with self.assertRaisesRegex(ValueError,'bad profile'):runner.capture_all(args)
        self.assertTrue((output/'map-14/receipt.json').is_file())

    def test_live_game_blocks_restoration_and_records_cleanup_failure(self):
        output=self.root/'output';output.mkdir()
        args=SimpleNamespace(install=self.root,profile=self.root,end_frame=36)
        with patch.object(runner.live_session,'require_closed',side_effect=[None,RuntimeError('game remains')]), \
             patch.object(runner.live_session,'stage'), \
             patch.object(runner,'set_map',side_effect=ValueError('bad profile')), \
             patch.object(runner.live_session,'restore') as restore:
            with self.assertRaisesRegex(RuntimeError,'game remains'):runner.capture(args,output,14)
        restore.assert_not_called()
        receipt=json.loads((output/'receipt.json').read_text())
        self.assertFalse(receipt['settings_restored']);self.assertIn('game remains',receipt['cleanup_error'])

    def test_a_game_that_stands_on_one_frame_is_a_hang(self):
        ask=runner.hang_verdict
        self.assertEqual(ask(None,None,5,120),(None,None))
        self.assertEqual(ask(620,None,10,120),((620,10),None))
        self.assertEqual(ask(620,(620,10),129,120),((620,10),None))
        self.assertEqual(ask(620,(620,10),130,120),((620,10),'hang'))
        self.assertEqual(ask(621,(620,10),900,120),((621,900),None))
        self.assertEqual(ask(620,(620,10),9000,0),(None,None))

    def test_the_quiet_watch_counts_from_the_last_growth_past_frame_0(self):
        ask=runner.quiet_verdict
        self.assertEqual(ask(None,(32,),None,900,120),(None,None),'no frame yet: the stall rule\'s')
        self.assertEqual(ask(0,(64,),((64,),0),900,120),(None,None),'on frame 0: not watched')
        self.assertEqual(ask(5,(224,),None,10,120),(((224,),10),None))
        self.assertEqual(ask(5,(224,),((224,),10),129,120),(((224,),10),None))
        self.assertEqual(ask(5,(224,),((224,),10),130,120),(((224,),10),'stalled'))
        self.assertEqual(ask(5,(256,),((224,),10),900,120),(((256,),900),None),'growth on one frame is a game alive')
        self.assertEqual(ask(5,(224,),((224,),10),9000,0),(None,None))

    def test_a_trace_that_stops_growing_past_frame_0_ends_the_take_as_sigterm_does(self):
        # run2971's first launch, 2026-12-25: the trace stopped four minutes
        # in and the take stood to 45, under `--timeout 3600`.
        signals=[]
        output,receipt,_,exc=self.run_takes([('play',[1,2,3])],on_killpg=lambda pid,sig:signals.append(sig),
                                            trace_stall_seconds=120)
        self.assertEqual(signals,[signal.SIGTERM])
        said=''.join(traceback.format_exception_only(exc)).splitlines()[-1]
        self.assertIn('STALLED',said);self.assertIn('last frame 3',said);self.assertIn('120 s',said)
        self.assertEqual((receipt['success'],receipt['settings_restored'],receipt['stalled_at_frame']),(False,True,3))

    def test_a_trace_at_its_end_frame_is_the_end_rule_s(self):
        _,receipt,_,exc=self.run_takes([('play',[1,36])],trace_stall_seconds=30)
        self.assertIn('ended by the runner (Loop 3938)',receipt['ended_by_runner'])
        self.assertNotIn('STALLED',str(exc))

    def test_a_stalled_take_files_nothing(self):
        out=self.root/'run9'
        def capture(args,output,style):
            output.mkdir();(output/'receipt.json').write_text('{}')
            raise RuntimeError('STALLED')
        with patch.object(runner,'capture',side_effect=capture),self.assertRaises(RuntimeError):
            runner.capture_all(SimpleNamespace(output=out,maps=(17,)))
        self.assertTrue((out/'map-17/receipt.json').is_file())
        self.assertFalse((out/'receipt.json').exists())

    def test_every_take_is_watched_unless_told_otherwise(self):
        args=runner.parser().parse_args(['-','o','-'])
        self.assertEqual(args.trace_stall_seconds,120)

    def test_a_game_winding_down_is_waited_for_and_one_that_stays_refuses(self):
        now=[0.0]
        def sleep(s):now[0]+=s
        still=RuntimeError('close the original game')
        with patch.object(runner,'require_closed',side_effect=[still,still,still,None]) as asked:
            self.assertEqual(runner.wait_closed(sleep=sleep,clock=lambda:now[0]),1.5)
        self.assertEqual(asked.call_count,4)
        with patch.object(runner,'require_closed'):
            self.assertEqual(runner.wait_closed(sleep=sleep,clock=lambda:now[0]),0)
        with patch.object(runner,'require_closed',side_effect=still):
            with self.assertRaisesRegex(RuntimeError,'close the original game'):
                runner.wait_closed(sleep=sleep,clock=lambda:now[0])
        self.assertEqual(now[0],1.5+runner.CLOSE_GRACE)

    def test_every_backed_up_file_is_verified(self):
        output=self.root/'output';profile=self.root/'profile'
        for root in (output/'settings-backup',profile):
            (root/'PlayerProfile').mkdir(parents=True)
            for name in runner.live_session.NAMES:
                (root/name).write_bytes(b'ini')
            (root/'PlayerProfile'/'Player.dat').write_bytes(b'profile')
        self.assertEqual(runner.verify_restored(output,profile),4)
        (profile/'PlayerProfile'/'Player.dat').write_bytes(b'changed')
        with self.assertRaises(ValueError):runner.verify_restored(output,profile)



class ATakeCarriesItsFilesDefines(unittest.TestCase):
    """The pass of 2026-12-25: run2971's first launch carried no
    `RON_IGNORE_BROKEN_REPLAY`, which run2960 and run2967 of the same game
    file had, and stood 45 minutes. The filed takes' receipts say what each
    carried (`staged.tracer_defs`)."""

    # A recording's identity prefix: the header, an empty version, its 54 bytes.
    GAME = b'\x16\x42' + b'\0' * 58

    def setUp(self):
        tmp = tempfile.TemporaryDirectory(); self.addCleanup(tmp.cleanup)
        self.golden = Path(tmp.name)
        self.rcx = self.golden / 'recordings' / 'item1-row1.rcx'
        self.rcx.parent.mkdir(); self.rcx.write_bytes(self.GAME)

    def filed(self, name, launched, defs, success=True, sha=None):
        d = self.golden / name; d.mkdir()
        (d / 'receipt.json').write_text(json.dumps([{
            'success': success, 'launched_at': launched, 'staged': {'tracer_defs': defs},
            'recording': {'path': 'elsewhere.rcx', 'sha256': sha or runner.sha(self.rcx)}}]))

    def ask(self, *defs):
        return runner.defs_differ_line(self.rcx, list(defs), self.golden)

    def test_a_launch_that_carries_fewer_than_the_newest_take_is_named(self):
        self.filed('run2960', '2026-12-24T20:47:55-0500', ['RON_CHECKSUMS', 'RON_IGNORE_BROKEN_REPLAY'])
        self.filed('run2967', '2026-12-24T21:17:17-0500',
                   ['RON_CHECKSUMS', 'RNG_FROM=4414', 'RON_IGNORE_BROKEN_REPLAY', 'RON_FAST_PLAYBACK'])
        why = self.ask('RON_CHECKSUMS', 'RNG_FROM=21677')
        for part in ('RON_IGNORE_BROKEN_REPLAY', 'run2967', 'item1-row1.rcx', 'DEFS DIFFER: '):
            self.assertIn(part, why)
        # A define's value is the take's own, and the pace's defines are the runner's.
        self.assertNotIn('RNG_FROM', why)
        self.assertNotIn('RON_FAST_PLAYBACK', why)
        self.assertIsNone(self.ask('RON_IGNORE_BROKEN_REPLAY', 'RON_CHECKSUMS', 'RNG_FROM=1', 'RON_RANGES'))

    def test_the_newest_filed_take_of_this_file_alone_is_read(self):
        self.assertIsNone(self.ask(), 'a first take has nothing to carry')
        self.filed('run3', '2026-12-24T09:00:00-0500', ['RON_A'])
        self.filed('run2', '2026-12-24T10:00:00-0500', ['RON_B'])
        self.filed('run4', '2026-12-24T11:00:00-0500', ['RON_C'], success=False)
        self.filed('run5', '2026-12-24T12:00:00-0500', ['RON_D'], sha='0' * 64)
        self.filed('stalled-run6', '2026-12-24T13:00:00-0500', ['RON_E'])
        (self.golden / 'run7').mkdir(); (self.golden / 'run7/receipt.json').write_text('{')
        self.assertIsNone(self.ask('RON_B'))
        self.assertIn('RON_B', self.ask('RON_A'))
        self.assertIn('run2', self.ask('RON_A'))

    def launch(self, *extra):
        """`main` up to the check, on this archive: what it printed and how it ended."""
        class Past(Exception): pass
        import io
        from contextlib import redirect_stdout
        argv = ['x', '-', str(self.golden / 'run9'), '-', '--recording', str(self.rcx),
                '--tracer-def', 'RON_CHECKSUMS', *extra]
        out = io.StringIO()
        with patch.object(sys, 'argv', argv), patch.dict(os.environ, {'RON_GOLDEN': str(self.golden)}), \
             patch.object(runner, 'settle_timeout', side_effect=Past), redirect_stdout(out):
            try: runner.main()
            except Past: return 'past', out.getvalue()
            except SystemExit as e: return e.code, out.getvalue()

    LINE = 'DEFS DIFFER: item1-row1.rcx lacks RON_IGNORE_BROKEN_REPLAY, which run2967 carried'

    def test_by_default_the_command_says_it_and_goes_on(self):
        # The pass's ruling: 86 of 421 later takes would have been refused,
        # and every one filed whole.
        self.filed('run2967', '2026-12-24T21:17:17-0500', ['RON_CHECKSUMS', 'RON_IGNORE_BROKEN_REPLAY'])
        self.assertEqual(self.launch(), ('past', self.LINE + '\n'))
        self.assertEqual(self.launch('--defs-differ'), ('past', self.LINE + '\n'), 'accepted, and changes nothing')
        self.assertEqual(self.launch('--tracer-def', 'RON_IGNORE_BROKEN_REPLAY'), ('past', ''))

    def test_defs_strict_refuses_before_a_lane_is_taken(self):
        self.filed('run2967', '2026-12-24T21:17:17-0500', ['RON_CHECKSUMS', 'RON_IGNORE_BROKEN_REPLAY'])
        # `waitrun.sh` reads this line as the capture's verdict at once.
        self.assertEqual(self.launch('--defs-strict'), (1, f'=== capture failed: not launched: {self.LINE}\n'))
        self.assertEqual(self.launch('--defs-strict', '--tracer-def', 'RON_IGNORE_BROKEN_REPLAY')[0], 'past')

    def test_a_define_that_only_records_is_never_named(self):
        self.filed('run1', '2026-12-24T21:17:17-0500',
                   ['RON_CHECKSUMS', 'RON_RANGES', 'RNG_MASK=0xfff', 'RNG_FROM=1', 'RON_STATE_FRAME=5', 'FS_MS=30000u',
                    'RON_STATE_PLAN="p.h"', 'RON_TARGET_PROBE', 'RON_ORDER_CAPSULE', 'RON_SEARCH_CENSUS'])
        self.assertIsNone(self.ask())

    def test_the_take_s_own_log_and_receipt_carry_the_line(self):
        case = RunnerTest(); case.setUp(); self.addCleanup(case.doCleanups)
        output, receipt, _, _ = case.run_takes([('fault', 41)] * 3, defs_line=self.LINE)
        self.assertEqual((output / 'build.log').read_text(), self.LINE + '\n')
        self.assertEqual(receipt['defs_differ'], self.LINE)


if __name__=='__main__':unittest.main()
