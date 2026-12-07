"""dumpfile.py: a dump opened by its path, whole or in pieces (item 5097).

A text dump past two billion bytes is kept in pieces (`tools/trace/split.py
--dumps`, item 5034): `gamelog-….txt`, `.txt.1`, `.txt.2`, …, the first
piece under the dump's own name. A script that calls `open(path)` on such a
dump reads the first piece, a gigabyte, as the whole dump and says nothing
(parked 5034a). `open_dump` takes `open`'s arguments and reads the pieces
as one file; a dump in one file is opened by `open` itself.

    import dumpfile
    with dumpfile.open_dump(path, encoding="utf-8", errors="replace") as fh:
        for line in fh: …

`size(path)` is the dump's length, every piece's: `os.path.getsize` on a
split dump is the first piece's. `tools/explore/test_dumpfile.py` holds
every raw `open` under `tools/gamelog/` to a reason, as
`rondata::capture::readers` holds the crate's.
"""
import io
import os


def pieces(path):
    """`[path, path.1, …]`: the dump's files, in order (`split.pieces`)."""
    out, k = [os.fspath(path)], 1
    while os.path.isfile(f'{os.fspath(path)}.{k}'):
        out.append(f'{os.fspath(path)}.{k}')
        k += 1
    return out


def size(path):
    """The dump's length: every piece's."""
    return sum(os.path.getsize(p) for p in pieces(path))


class Pieces(io.RawIOBase):
    """The pieces' bytes in order, read and seeked as one file."""

    def __init__(self, paths):
        self.files = [open(p, 'rb') for p in paths]
        self.starts, at = [], 0
        for f in self.files:
            self.starts.append(at)
            at += os.fstat(f.fileno()).st_size
        self.length, self.at = at, 0

    def readable(self):
        return True

    def seekable(self):
        return True

    def tell(self):
        return self.at

    def seek(self, offset, whence=io.SEEK_SET):
        base = {io.SEEK_SET: 0, io.SEEK_CUR: self.at, io.SEEK_END: self.length}[whence]
        if base + offset < 0:
            raise OSError('a seek before the dump\'s start')
        self.at = base + offset
        return self.at

    def readinto(self, buf):
        k = len(self.starts) - 1
        while k > 0 and self.starts[k] > self.at:
            k -= 1
        if self.at >= self.length:
            return 0
        f = self.files[k]
        f.seek(self.at - self.starts[k])
        end = self.starts[k + 1] if k + 1 < len(self.starts) else self.length
        n = f.readinto(memoryview(buf)[:min(len(buf), end - self.at)])
        self.at += n
        return n

    def close(self):
        for f in self.files:
            f.close()
        super().close()


def open_dump(path, mode='r', buffering=-1, encoding=None, errors=None, newline=None):
    """`open(path, mode, …)` for reading a dump, across its pieces."""
    if any(c in mode for c in 'wax+'):
        raise ValueError(f'open_dump reads: mode {mode!r}')
    paths = pieces(path)
    if len(paths) == 1:
        return open(path, mode, buffering, encoding, errors, newline)
    raw = io.BufferedReader(Pieces(paths), buffer_size=1 << 20 if buffering in (-1, 0, 1) else buffering)
    if 'b' in mode:
        return raw
    return io.TextIOWrapper(raw, encoding=encoding or 'utf-8', errors=errors, newline=newline)
