#!/usr/bin/env python3
"""archive_compress.py — the pass's first act: the archives compressed in
place, one tree at a time, and the damage a compressor can leave looked for.

`afsctool -c -f -T LZFSE -J8 <tree>` on `~/ron-data`, then on `~/ron-golden`,
never both in one run. Since 2026-11-23 a filed take is a hard link
(`tools/gamelog/filerun.py`, DECISIONS 155 §6), so one inode has a name in
each tree. Given both trees at once the compressor queues both names, two of
its workers take the one inode together, and the loser leaves the file with
its data in the resource fork, a valid `com.apple.decmpfs` header and **no
`UF_COMPRESSED` flag**: it reads as zero bytes. Measured on 24 linked pairs
of 44 MB: 17 came out so (DECISIONS 156 §6). Four trace logs in the archive
did on the pass of 2026-11-23, third.

Nothing is lost in that state. `--repair` checks the header, sets the flag
and reads the file back to the length the header declares.

    python3 tools/archive_compress.py            # split, compress, scan
    python3 tools/archive_compress.py --check    # scan only
    python3 tools/archive_compress.py --repair   # scan, and mend what it finds

The compressor also takes a file that is open for writing: the writer's
next write fails, and a script whose log it was ends with nothing said. The
pass of 2026-11-25, second, lost this tool's own output and its acts' log
that way, both under `~/ron-data`. So a run that would compress refuses,
exit 2, while its own stdout or stderr is a file under one of its trees,
and nothing else of a pass writes under them until it exits.

**A compressor is stopped at a bound** (the pass of 2026-12-28, evening): one
had printed `100%` on a 36 MB tree and waited on its own dead workers for 30
minutes at 0 % CPU, a pass's acts behind it. A tree has five minutes and a
second for every 20 MB not compressed yet ([`bound`]); then the child is
terminated, one `timed out:` line names the tree, what the scan finds under it
is mended as by `--repair`, and the next tree goes on.

**A packet is read-only once it is filed** (the pass of 2026-12-29). A rig
handed a packet's path where it takes its output wrote 28 KB over run1629's,
918 MB with no copy. Every `frame-snapshot*.bin` under the trees loses its
write bits here ([`protect`]), after the compressor, and at a capture's filing
(`unattended_capture.file_packets`). Neither the compressor nor `--repair`
needs them, and both leave the mode as it stands (measured, and a test). It
stops an `open` for writing, not a rename or a removal.

Exit 0 when the scan finds nothing (or mended everything), 1 when a file
stands damaged, 2 when the run is refused, 3 when a tree timed out and no
file stands damaged.
"""
import argparse
import fcntl
import os
import shutil
import stat
import struct
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
TREES = (Path.home() / 'ron-data', Path.home() / 'ron-golden')
AFSCTOOL = ('afsctool', '/opt/homebrew/bin/afsctool', '/usr/local/bin/afsctool')
UF_COMPRESSED = 0x20
WRITABLE = 0o222
PACKETS = 'frame-snapshot*.bin'
DECMPFS = 'com.apple.decmpfs'
# Off the runs on disk (2026-12-28). Both archives and their scan, 750,000
# files and 35 GB no compressor shrinks, took 136 to 173 s in seven passes;
# of 465 runs over one take's tree the longest is 12 s, and that one, 0.14 GB
# beside gates, is the slowest a byte: 12 MB a second. So five minutes is
# more than any run needed, and the second term is for a tree filed raw.
FLOOR_S = 300
RAW_BYTES_A_SECOND = 20_000_000
STOP_S = 30  # from the terminate to the kill


class Refused(Exception):
    pass


def damaged(st):
    """A regular file that reads empty, holds blocks, and is not flagged
    compressed: the state the compressor's race leaves."""
    return (stat.S_ISREG(st.st_mode) and st.st_size == 0 and st.st_blocks > 0
            and not st.st_flags & UF_COMPRESSED)


def scan(trees):
    """`{inode: [paths]}` of the damaged files under `trees`."""
    found = {}
    for tree in trees:
        for d, _, files in os.walk(tree):
            for f in files:
                p = os.path.join(d, f)
                try:
                    st = os.lstat(p)
                except OSError:
                    continue
                if damaged(st):
                    found.setdefault((st.st_dev, st.st_ino), []).append(p)
    return found


def protect(trees):
    """Take the write bits off every packet under `trees`; the paths changed."""
    done = []
    for tree in trees:
        for p in sorted(Path(tree).rglob(PACKETS)):
            st = p.lstat()
            if stat.S_ISREG(st.st_mode) and st.st_mode & WRITABLE:
                p.chmod(stat.S_IMODE(st.st_mode) & ~WRITABLE)
                done.append(p)
    return done


def header(path):
    """The uncompressed length the file's `com.apple.decmpfs` declares."""
    out = subprocess.run(['xattr', '-px', DECMPFS, str(path)], capture_output=True, text=True)
    if out.returncode != 0:
        raise Refused(f'{path}: no {DECMPFS}')
    raw = bytes.fromhex(''.join(out.stdout.split()))
    if len(raw) < 16 or raw[:4] != b'fpmc':
        raise Refused(f'{path}: {DECMPFS} is not a compression header')
    return struct.unpack('<Q', raw[8:16])[0]


def repair(path):
    """Set the flag the compressor did not, and read the file back whole.
    Returns its length. The flag comes off again if the read is short."""
    st = os.lstat(path)
    if not damaged(st):
        raise Refused(f'{path}: not in the damaged state')
    want = header(path)
    os.chflags(path, st.st_flags | UF_COMPRESSED)
    got = 0
    try:
        with open(path, 'rb') as f:
            while chunk := f.read(1 << 20):
                got += len(chunk)
    except OSError:
        got = -1
    if got != want:
        os.chflags(path, st.st_flags)
        raise Refused(f'{path}: read {got} bytes where the header declares {want}; the flag is off again')
    return got


def output_under(trees, fds=(1, 2)):
    """The first of `fds` that is a regular file under one of `trees`, as
    its path; `None` when none is. A pipe, a terminal and a file elsewhere
    are none of the compressor's."""
    roots = [Path(t).resolve() for t in trees]
    for fd in fds:
        try:
            if not stat.S_ISREG(os.fstat(fd).st_mode):
                continue
            raw = fcntl.fcntl(fd, fcntl.F_GETPATH, b'\0' * 1024)
        except (OSError, AttributeError, ValueError):
            continue
        path = Path(os.fsdecode(raw.split(b'\0', 1)[0])).resolve()
        if any(path.is_relative_to(root) for root in roots):
            return path
    return None


def bound(tree):
    """The seconds a compressor run over `tree` may take: `FLOOR_S`, and the
    bytes no compressor has taken yet at `RAW_BYTES_A_SECOND`."""
    raw = 0
    for d, _, files in os.walk(tree):
        for f in files:
            try:
                st = os.lstat(os.path.join(d, f))
            except OSError:
                continue
            if stat.S_ISREG(st.st_mode) and not st.st_flags & UF_COMPRESSED:
                raw += st.st_size
    return FLOOR_S + raw // RAW_BYTES_A_SECOND


def bounded(argv, seconds, **sink):
    """Run `argv` for at most `seconds`; whether it was stopped there."""
    with subprocess.Popen(argv, **sink) as child:
        try:
            child.wait(timeout=seconds)
            return False
        except subprocess.TimeoutExpired:
            child.terminate()
            try:
                child.wait(timeout=STOP_S)
            except subprocess.TimeoutExpired:
                child.kill()
            return True
        except BaseException:
            child.kill()
            raise


def compress(trees, run=bounded, quiet=False):
    """One compressor run a tree, in turn: the trees stopped at their bound,
    or None with no `afsctool` here."""
    exe = next((e for e in AFSCTOOL if shutil.which(e)), None)
    if exe is None:
        return None
    sink = {'stdout': subprocess.DEVNULL, 'stderr': subprocess.DEVNULL} if quiet else {}
    late = []
    for tree in trees:
        seconds = bound(tree)
        if run([exe, '-c', '-f', '-T', 'LZFSE', '-J8', str(tree)], seconds=seconds, **sink):
            late.append(tree)
            # On a line of its own: the compressor's last print ends none.
            print(f'\ntimed out: {exe} on {tree} stood at its bound of {seconds} s and was stopped; what it left is '
                  'scanned and mended below, and the tree may hold files not compressed yet', flush=True)
    return late


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('--check', action='store_true', help='scan only')
    ap.add_argument('--repair', action='store_true', help='scan, and mend what it finds')
    ap.add_argument('trees', nargs='*', type=Path, help='default: ~/ron-data ~/ron-golden')
    args = ap.parse_args(argv)
    trees = args.trees or [t for t in TREES if t.is_dir()]
    late = []
    if not (args.check or args.repair):
        inside = output_under(trees)
        if inside is not None:
            print(f'refused: this run writes to {inside}, a file under a tree it would compress; the '
                  'compressor takes an open file and every later write to it fails. Send the output '
                  'outside the trees.', file=sys.stderr)
            return 2
        if not args.trees:
            # The ranges records and the text dumps past two billion bytes
            # (DECISIONS 149 §1; item 5034), each in pieces the compressor takes.
            # `--dumps` since the pass of 2026-12-07 (DECISIONS 178 §4): the
            # pass before took it and undid it, its gate red on a reader
            # that opened a dump's path itself (177 §9); item 5097 moved
            # every such reader in `rondata` and `tools/gamelog/` behind one
            # door and holds the rest to a count.
            subprocess.run([sys.executable, str(ROOT / 'trace/split.py'), '--archive'], check=False)
            subprocess.run([sys.executable, str(ROOT / 'trace/split.py'), '--dumps'], check=False)
        late = compress(trees)
        if late is None:
            late = []
            print('afsctool is not on this PATH: nothing compressed')
        print(f'packets: {len(protect(trees))} made read-only')
    found = scan(trees)
    left = 0
    for names in found.values():
        if args.repair or any(Path(n).is_relative_to(tree) for n in names for tree in late):
            try:
                print(f'mended, {repair(names[0])} bytes: {" = ".join(names)}')
                continue
            except Refused as e:
                print(e)
        else:
            print(f'reads empty and holds its data: {" = ".join(names)}')
        left += 1
    print(f'scan: {len(found)} damaged, {left} standing' + ('; --repair mends them' if left and not args.repair else ''))
    return 1 if left else 3 if late else 0


if __name__ == '__main__':
    sys.exit(main())
