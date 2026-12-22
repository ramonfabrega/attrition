#!/usr/bin/env python3
"""Build `Attrition.app`: the client a person opens with no terminal.

Item 5463 (`docs/CLIENT_INPUT.md` §100, `docs/DECISIONS.md` entry 204).

    python3 tools/build_app.py                  # cargo build --release -p client,
                                                # then target/Attrition.app
    python3 tools/build_app.py --out DIR.app    # elsewhere
    python3 tools/build_app.py --binary PATH    # bundle a client already built
                                                # (the P29 test's way), no cargo

It leaves the commit it was built from in the bundle
(`Contents/Resources/commit.txt`, `-dirty` after it when the tree was not
clean), which `tools/against_original.py` reads to score a person's game on
the build it was played on. A `--binary` bundle carries none: nothing here
says what that binary was built from.

The bundle is the release binary, a launcher, an `Info.plist` and an icon
drawn here. Opened, it starts the client with no argument: the install is
found (remembered, a Steam library, a Wine prefix) or asked for, and the
window opens on the lobby page. Its output is appended to
`~/Library/Application Support/Attrition/Logs/client.log`.

Nothing from an install is in it, and it is built under `target/`, never
committed. No signing, notarization or updater: a copy to another Mac is
`rsync -a target/Attrition.app other:/Applications/` and the install beside
it (or anywhere, chosen once).
"""

import argparse
import math
import os
import shutil
import struct
import subprocess
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
IDENTIFIER = 'local.attrition.client'
NAME = 'Attrition'
STAMP = 'Contents/Resources/commit.txt'

INFO_PLIST = """<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
\t<key>CFBundleName</key>
\t<string>{name}</string>
\t<key>CFBundleDisplayName</key>
\t<string>{name}</string>
\t<key>CFBundleIdentifier</key>
\t<string>{identifier}</string>
\t<key>CFBundleExecutable</key>
\t<string>{name}</string>
\t<key>CFBundleIconFile</key>
\t<string>{name}</string>
\t<key>CFBundlePackageType</key>
\t<string>APPL</string>
\t<key>CFBundleShortVersionString</key>
\t<string>{version}</string>
\t<key>CFBundleVersion</key>
\t<string>{version}</string>
\t<key>LSMinimumSystemVersion</key>
\t<string>11.0</string>
\t<key>LSApplicationCategoryType</key>
\t<string>public.app-category.strategy-games</string>
\t<key>NSHighResolutionCapable</key>
\t<true/>
</dict>
</plist>
"""

# The launcher: the client with the arguments the system gives (none, or an
# older Finder's `-psn_…`, which the client reads as none), its output in
# the support directory's log, cut at 1 MiB to one old copy.
LAUNCHER = """#!/bin/sh
# Attrition.app's start (item 5463, tools/build_app.py).
logs="$HOME/Library/Application Support/Attrition/Logs"
mkdir -p "$logs"
log="$logs/client.log"
if [ -f "$log" ] && [ "$(stat -f %z "$log")" -gt 1048576 ]; then
  mv -f "$log" "$log.1"
fi
echo "--- $(date '+%Y-%m-%d %H:%M:%S') start" >>"$log"
exec "$(dirname "$0")/client" "$@" >>"$log" 2>&1
"""


def version():
    """The client crate's own version, from its Cargo.toml."""
    for line in (ROOT / 'crates/client/Cargo.toml').read_text().splitlines():
        if line.startswith('version'):
            return line.split('"')[1]
    raise SystemExit('build_app: no version in crates/client/Cargo.toml')


def commit_of(root):
    """The commit `root`'s tree stands on, `-dirty` after it when the tree is
    not clean; None outside a repository."""
    def git(*args):
        return subprocess.run(['git', *args], cwd=root, capture_output=True, text=True)
    head = git('rev-parse', 'HEAD')
    if head.returncode:
        return None
    status = git('status', '--porcelain')
    return head.stdout.strip() + ('-dirty' if status.returncode or status.stdout.strip() else '')


def png(size, pixel):
    """A PNG of `size` square, RGBA from `pixel(x, y) -> (r, g, b, a)`."""
    rows = bytearray()
    for y in range(size):
        rows.append(0)
        for x in range(size):
            rows.extend(pixel(x, y))

    def chunk(kind, data):
        body = kind + data
        return struct.pack('>I', len(data)) + body + struct.pack('>I', zlib.crc32(body) & 0xffffffff)

    header = struct.pack('>IIBBBBB', size, size, 8, 6, 0, 0, 0)
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', header)
            + chunk(b'IDAT', zlib.compress(bytes(rows), 9)) + chunk(b'IEND', b''))


def clamp01(v):
    return 0.0 if v < 0 else 1.0 if v > 1 else v


def icon_pixel(size):
    """The icon, drawn in the unit square: a border's ring on dark ground,
    three figures inside it and one outside, bleeding (the namesake)."""
    s = float(size)
    # Apple's grid: the body is 824 of 1024, centred, corner radius 185.
    inset, body, radius = 100 / 1024, 824 / 1024, 185 / 1024
    figures_in = [(0.44, 0.47), (0.55, 0.44), (0.50, 0.56)]
    figure_out = (0.79, 0.74)

    def pixel(x, y):
        u, v = (x + 0.5) / s, (y + 0.5) / s
        px = 1.0 / s
        # Rounded square's coverage.
        lx, ly = u - inset, v - inset
        dx = max(radius - lx, 0, lx - (body - radius))
        dy = max(radius - ly, 0, ly - (body - radius))
        corner = (dx * dx + dy * dy) ** 0.5 - radius if dx > 0 and dy > 0 else max(
            -lx, -ly, lx - body, ly - body)
        cover = clamp01(0.5 - corner / px)
        if cover == 0:
            return (0, 0, 0, 0)
        # Ground: dark olive, lighter towards the top.
        r, g, b = 0.16 + 0.06 * (1 - v), 0.20 + 0.06 * (1 - v), 0.13
        # The border: a ring round the centre, dashed.
        cx, cy = u - 0.5, v - 0.5
        d = (cx * cx + cy * cy) ** 0.5
        ring = clamp01(0.5 - (abs(d - 0.27) - 0.022) / px)
        if ring > 0:
            dash = 0.5 + 0.5 * math.cos(math.atan2(cy, cx) * 18)
            ring *= 0.55 + 0.45 * dash
            r, g, b = r + (0.78 - r) * ring, g + (0.12 - g) * ring, b + (0.12 - b) * ring
        # The figures: pale inside the border, red outside it.
        for (fx, fy), colour in [(f, (0.93, 0.90, 0.80)) for f in figures_in] + [
                (figure_out, (0.85, 0.22, 0.18))]:
            fd = ((u - fx) ** 2 + (v - fy) ** 2) ** 0.5
            a = clamp01(0.5 - (fd - 0.035) / px)
            if a > 0:
                r, g, b = (r + (colour[0] - r) * a, g + (colour[1] - g) * a,
                           b + (colour[2] - b) * a)
        return (int(r * 255), int(g * 255), int(b * 255), int(cover * 255))

    return pixel


def icns():
    """An `.icns` of the icon at 128, 256 and 512, each a PNG entry."""
    entries = b''
    for kind, size in [(b'ic07', 128), (b'ic08', 256), (b'ic09', 512)]:
        data = png(size, icon_pixel(size))
        entries += kind + struct.pack('>I', len(data) + 8) + data
    return b'icns' + struct.pack('>I', len(entries) + 8) + entries


def is_our_bundle(path):
    """Whether `path` is a bundle this script made (so it may be replaced)."""
    plist = path / 'Contents/Info.plist'
    return plist.is_file() and IDENTIFIER in plist.read_text(errors='replace')


def assemble(binary, out, commit=None):
    """`out` (an `.app`) holding `binary`, replacing a bundle of ours there,
    stamped with the `commit` it was built from when that is known."""
    if out.suffix != '.app':
        raise SystemExit(f'build_app: {out} does not end in .app')
    if out.exists() and not is_our_bundle(out):
        raise SystemExit(f'build_app: {out} exists and is not a bundle of ours; not replacing it')
    work = out.with_name(out.name + '.part')
    if work.exists():
        shutil.rmtree(work)
    macos = work / 'Contents/MacOS'
    resources = work / 'Contents/Resources'
    macos.mkdir(parents=True)
    resources.mkdir()
    (work / 'Contents/Info.plist').write_text(
        INFO_PLIST.format(name=NAME, identifier=IDENTIFIER, version=version()))
    (work / 'Contents/PkgInfo').write_text('APPL????')
    shutil.copy2(binary, macos / 'client')
    launcher = macos / NAME
    launcher.write_text(LAUNCHER)
    launcher.chmod(0o755)
    (resources / f'{NAME}.icns').write_bytes(icns())
    if commit:
        (work / STAMP).write_text(f'{commit}\n')
    if out.exists():
        shutil.rmtree(out)
    work.rename(out)
    return out


def main():
    p = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    p.add_argument('--binary', type=Path,
                   help='a client binary already built; without it, cargo builds the release one')
    p.add_argument('--out', type=Path, help='the bundle (default: <target>/Attrition.app)')
    a = p.parse_args()
    target = Path(os.environ.get('CARGO_TARGET_DIR', ROOT / 'target'))
    binary, commit = a.binary, None
    if binary is None:
        commit = commit_of(ROOT)
        subprocess.run(['cargo', 'build', '--release', '-p', 'client'], cwd=ROOT, check=True)
        if commit and commit != commit_of(ROOT):
            commit = commit.removesuffix('-dirty') + '-dirty'  # the tree moved under the build
        binary = target / 'release/client'
    if not binary.is_file():
        raise SystemExit(f'build_app: no binary at {binary}')
    out = assemble(binary, (a.out or target / f'{NAME}.app').resolve(), commit)
    print(f'app: {out} ({commit or "no commit stamp: a binary built elsewhere"})')
    if a.binary is None:
        print(f'open it: open "{out}"   (or drag it to /Applications)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
