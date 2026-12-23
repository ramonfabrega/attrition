#!/usr/bin/env python3
"""The queue's own ledger: an item may not leave `docs/QUEUE.md` in silence.

`docs/QUEUE.md` **deletes** rather than strikes, and the deletion is the
claim that the item is finished — its story moved to `docs/JOURNAL.md`,
which is indexed by the item's number. That is the discipline, and it is
already the practice: of the 168 numbers retired from the queue before this
guard existed, **165 are named in the journal**.

The three that were not are why this exists. On 2026-09-06 the post-crash
rewrite that landed item 227 (`8b37e5f`, whose own message reads "Recovered
from the worktree the crash left behind") shed 196 lines of queue, and five
consecutive items went with it — 230 through 234, the only run of its kind
in the file's whole history. Two of them (230, 231) had in fact landed.
Three had not: 232's `Levels::for_player` still answers `Levels::BASE`,
233's `process_building` still keys its phase on `frame + b`, and 234's
work was found on 2026-09-07 sitting uncommitted in a reaped worktree —
406 lines of `anim.rs` that no branch carried (branch `rescue-234`).

Nothing noticed for a day, because every check anyone ran was a *branch*
check and the loss was one level below it. So the rule becomes a guard:

    a number that leaves the queue is either named in the journal
    (`item N`) or carries a line in `docs/audit/queue-ledger.md`
    saying where it went.

A number missing from both is a **failure** — that is the silent loss this
was written for. A ledger line for a number that is live in the queue again
is reported and does not fail: an item can be re-booked, and the ledger is
allowed to lag by a commit.

Two more checks since 2026-09-17 (the third Fable pass):

    a number the queue REFERS to — `item N`, `takes N`, `N closes`,
    `(N)` — must have been booked at some point.

Item 304 was written into the queue twice as a dependency ("wire when 304
closes", "takes 304") and never booked, and the banked suspend branch
waited on a number that did not exist. And the journal is a directory as
well as a file: `docs/journal/*.md`, one entry per landing, written by the
worker — because `docs/JOURNAL.md` conflicted on 27 of the 58 merges
since 2026-09-06 (append-only means both sides add at the same anchor).
Both texts are one journal to this guard.

And since 2026-09-28 (the eighteenth pass, parked 1006) **an item number
is up to four digits wide**. Every pattern here was `\\d{1,3}`, so from
item 1000 on `1002. ` booked nothing and `(1003)` parked nothing: the
counts stood still for a tranche and twenty-odd items were booked and
deleted by hand. The width is one constant, `N`, and
`tools/explore/test_queueledger.py` fails on a pattern that spells its
own. Five digits stay out on purpose — a frame runs to 24,000.

And since 2026-11-12 (`docs/DECISIONS.md` entry 125) **there is no parked
file**. `docs/PARKED.md` had grown into a second queue with no cap — 16,858
lines, 1.49 MB, which no session could read — because this guard forbade a
number to leave and nothing gave one a way out. It is archived at
`ARCHIVE_REV`, its index is `docs/audit/parked-archive.md`, and a finding
that names no score is written in the journal file of the item that found
it. Four checks hold that:

    a number the parked file held live at the archive is accounted for;
    the archive's index is frozen — a row may be deleted, never added;
    `docs/PARKED.md` does not come back, and the handoff counts no backlog;
    a parked id the queue cites (`parked 4118a`) is a row of the index or
    is written in `docs/journal/*-item-4118.md`.

And since 2026-12-17 (the pass of that day, second) **a run the queue
names is a filed run**. `tools/brief.py` refuses a note that names a run
`docs/RUNS.md` holds no section for, and three passes running took their
open rows' ranges and filed none of them: run2490 to run2492 (the pass of
2026-12-16) and run2502 to run2507 (the pass of 2026-12-17) each stood in
a queue's items with no section, so the driver's first briefs of the
tranche were refused and each lane filed the pass's take for it. A lane's
take is filed by its brief's `--runs`; nothing asked a pass. So:

    a run the queue names (`run2502`, `run 2502`) has a `## run2502`
    section in `docs/RUNS.md`, unless the queue says it is to come
    (`run2508 reserved`, `the next run 2509`).

A run said to come whose directory already stands in the archive is a
note and never a failure: a lane out on its item has made its take and
files it at its landing, and the driver's reflex must not go red on it.
The pass that makes a take rewrites its item to name the take as made,
and from that edit on the section is owed.

Run from anywhere; `tools/guard.sh` runs it between edits.
"""

import os
import re
import io
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# The file an item may live in. There were two from 2026-09-07 to
# 2026-11-12, the second being the parked file; its last revision is read
# from git below, once, where its whole history was read on every run.
QUEUES = ["docs/QUEUE.md"]
# The last commit that held `docs/PARKED.md`, and the index made from it.
ARCHIVE_REV = "c819131da5a33e1ef1a01303d3476187ac3371fa"
ARCHIVE_PATH = "docs/PARKED.md"
ARCHIVE_INDEX = ROOT / "docs/audit/parked-archive.md"
# The index's rows on the day it was made. It may only fall.
ARCHIVE_ROWS = 1832
# A parked id: the item that found it and a letter or two.
PARKED_ID = r"\d{1,4}[a-z]{1,2}(?![\w])"
JOURNAL = ROOT / "docs/JOURNAL.md"
# One file per landing since 2026-09-17, written by the worker whose item it
# is; the single file above is the chronicle up to that day and the
# steering passes' own entries. A file's first line is the same `## date —
# item N: title` heading the single file uses, so both regexes below read
# the two texts as one.
JOURNAL_DIR = ROOT / "docs/journal"
LEDGER = ROOT / "docs/audit/queue-ledger.md"
# An item number: one to four digits, and not the head of a longer run.
N = r"\d{1,4}(?!\d)"
# The runs' ledger, and the archive a take's directory stands in.
RUNS = ROOT / "docs/RUNS.md"
GOLDEN = Path(os.environ.get("RON_GOLDEN") or Path.home() / "ron-golden")


def git(*args):
    return subprocess.run(
        ["git", *args], cwd=ROOT, capture_output=True, text=True, check=True
    ).stdout


def historical_blobs(refs):
    """Stream the same blobs as git show, in request order, one body at a time.

    No history/verdict cache: each invocation reads its own revision graph.
    Exchange one request/response at a time so neither pipe can fill while the
    other side is blocked. Preserve text-mode universal newline decoding.
    """
    refs = list(refs)
    if not refs:
        return
    if any(not ref or any(c in ref for c in '\n\r\0') for ref in refs):
        raise RuntimeError('invalid historical blob reference')
    # Keep the long-lived Git child's delta cache bounded too; no config file changes.
    command = ['git', '-c', 'core.deltaBaseCacheLimit=16m', 'cat-file', '--batch']
    with subprocess.Popen(command, cwd=ROOT, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        try:
            for ref in refs:
                child.stdin.write(ref.encode() + b'\n')
                child.stdin.flush()
                header = child.stdout.readline(4096)
                fields = header.rstrip(b'\n').split()
                if (not header.endswith(b'\n') or len(fields) != 3 or fields[1] != b'blob'
                        or not fields[2].isdigit()):
                    raise RuntimeError(f'cannot read historical blob: {ref}: {header!r}')
                size = int(fields[2])
                body = child.stdout.read(size)
                if len(body) != size or child.stdout.read(1) != b'\n':
                    raise RuntimeError(f'truncated historical blob: {ref}')
                with io.TextIOWrapper(io.BytesIO(body)) as text:
                    yield text.read()
            child.stdin.close()
            if child.wait() != 0:
                raise subprocess.CalledProcessError(child.returncode, command)
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()


def parens(text):
    """`(N)` and the slash-compound `(105/45)` — the compressed form a row
    takes once its item is finished-but-not-closed, and also the form a
    finding is *first* booked in when it rides another item's paragraph.
    Item 279 found the older `[\\d/,\\s]+` group pulling 7 and 11 out of
    "off by (11,7)" and booking both; a comma form was never used for items.
    """
    out = set()
    # Loop 3103 (the forty-first pass): `ally_i.min(7)` in a parked row is a
    # call, not a park — the ledger noted "7 is ledgered and live again" on
    # every gate of a tranche for it. A park's parenthesis follows a space,
    # a line start or punctuation, never an identifier or a dot.
    for group in re.findall(r"(?<![\w.])\((%s(?:/%s)*)\)" % (N, N), text):
        out |= {int(n) for n in group.split("/")}
    return out


def booked(text):
    """The item numbers a revision of the queue books.

    A booked item opens a paragraph — `N. **The claim**` after a blank
    line. The blank line is the discriminator that keeps prose out: the
    queue wraps its lines, so a sentence ending in a number ("the score is
    307. East Indies is unmoved...") puts a bare `307.` at the head of the
    next line and nothing else tells the two apart.
    """
    out = set()
    lines = text.split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"(%s)\.\s" % N, line)
        if m and (i == 0 or lines[i - 1].strip() == ""):
            out.add(int(m.group(1)))
    return out


def references(text):
    """The dependency forms an item writes about ANOTHER item — `item N`,
    `takes N`, `N closes` — the only forms that can name a number nobody
    booked, since `(N)` is itself a booking by the queue's convention.
    """
    refs = set()
    # A number an arrow follows is a count that moved, never an item:
    # `items` is a checksum line as well, and "items 5850 -> 6187" in a
    # booking read as item 5850, never booked (2026-11-27, a joint gate red
    # at its first step).
    for span in re.findall(
        r"\b(?:items?|takes)\s+(%s)\b(?!\s*(?:->|→))" % N, text, re.I
    ):
        refs.add(int(span))
    for span in re.findall(r"\b(%s)\s+closes\b" % N, text):
        refs.add(int(span))
    return refs


def named_in(journal):
    """The numbers the journal actually **names as items**, which is not
    the same as the numbers it contains: an entry's title carries frames,
    ticks and words too, and "the word 201 → 232" would otherwise close
    item 232 by coincidence. Two constructs count, and only these:

      `item N` / `items 168, 165 and half of 170` — the phrasing the
      working agreement asks for, including the entry that closes
      several at once;
      a heading whose **title opens with the number** — "2026-09-06 —
      117 is not a lobby click", the older form, where the number is the
      subject rather than a measurement.
    """
    named = set()
    # Case-insensitive since item 279: a heading reading `Item 289` failed
    # the 289/290 merge's deletion of it.
    for span in re.findall(r"items?\s+((?:%s|,|\s|and|half of)+)" % N, journal, re.I):
        named |= {int(x) for x in re.findall(N, span)}
    for h in [l for l in journal.split("\n") if l.startswith("## ")]:
        m = re.search(r"—\s*(%s)\b" % N, h)
        if m:
            named.add(int(m.group(1)))
    return named


def cited_parks(text):
    """The parked ids a queue cites: `parked 4118a`, `parked 4058a, 4058b`,
    `parked 4141a to 4141c`. Only an id that follows the word counts — a
    run is `run1561a`, and a bare `4118a` in prose may be anything.
    """
    out = set()
    lists = r"\bparked\s+(%s(?:(?:,|;|\s+to|\s+and)?\s+%s)*)" % (PARKED_ID, PARKED_ID)
    for span in re.findall(lists, text):
        out |= set(re.findall(PARKED_ID, span))
    return out


def unresolved_parks(cited, index_text, journals):
    """Of the cited ids, those written nowhere: not a row of the archive's
    index and not in the journal file of the item the id names.
    `journals` maps an item number to the text of its journal files.
    """
    rows = set(re.findall(r"^- \((%s)\) " % PARKED_ID, index_text, re.M))
    out = []
    for ident in sorted(cited):
        item = int(re.match(r"\d+", ident).group())
        if ident in rows or re.search(r"(?<![\w])%s(?![\w])" % ident, journals.get(item, "")):
            continue
        out.append(ident)
    return out


def named_runs(text):
    """The runs a queue names, each with whether the queue says it is to
    come: `run2508 reserved`, `the next run 2509`, or `run2874 is 5539's`
    with nothing after it while item 5539 is live here: the run is the
    lane's to make, and the item leaving makes it owed.
    A twin's letter is its number's (`run1561a` is run 1561), as
    `docs/RUNS.md`'s headings have it. One mention that says "to come" is
    enough: a reserved run is named again wherever its item is.
    A range said reserved says it of each run in it, in every spelling:
    `run2880 to 2883 reserved`, `run2880 to run2883 reserved`, `runs 2880
    to 2883 reserved` (item 5553: the first was refused at its first run,
    and the last was read as naming none).
    """
    out = {}
    for m in re.finditer(r"\bruns? ?(\d{3,4})\s+to\s+(?:run ?)?(\d{3,4})\s+reserved\b", text):
        out.update((n, True) for n in range(int(m.group(1)), int(m.group(2)) + 1))
    live = set(re.findall(r"(?m)^(\d{3,5})\. \*\*", text))
    for m in re.finditer(r"\brun ?(\d{3,4})(?!\d)", text):
        whose = re.match(r"[a-z]?\s+is\s+(\d{3,5})'s(?=\s*(?:[.,;:)]|$))", text[m.end():m.end() + 24])
        to_come = bool(re.match(r"[a-z]?\s+reserved\b", text[m.end():m.end() + 12])
                       or re.search(r"\bnext\s+$", text[max(0, m.start() - 8):m.start()])
                       or (whose and whose.group(1) in live))
        out[int(m.group(1))] = out.get(int(m.group(1)), False) or to_come
    return out


def unfiled_runs(queue_text, runs_text, on_disk=None):
    """The runs the queue names as made that `docs/RUNS.md` holds no
    section for, and the runs it says are to come whose directory stands in
    the archive (`on_disk(n)`; None on a machine without one): two lists,
    the first a failure and the second a note.
    """
    filed = {int(n) for n in re.findall(r"(?m)^## run(\d+)", runs_text)}
    owed, made = [], []
    for n, to_come in sorted(named_runs(queue_text).items()):
        if n in filed:
            continue
        if not to_come:
            owed.append(n)
        elif on_disk is not None and on_disk(n):
            made.append(n)
    return owed, made


def main():
    ever = {}
    ever_any = set()
    live = set()
    referenced = set()
    # Loop 4041 (the seventy-sixth pass): the queue files were read only when
    # they existed, so a moved docs/QUEUE.md left nothing booked and the guard
    # passed on nothing. The queue is required; the parked file may be absent
    # (an authored fixture holds the queue alone), and a run that read no
    # booking at all fails.
    if not (ROOT / QUEUES[0]).exists():
        print("FAIL: %s is not there — the guard read no queue and would pass on "
              "nothing (Loop 4041)" % QUEUES[0])
        return 1
    for queue in [q for q in QUEUES if (ROOT / q).exists()]:
        revisions = list(reversed(git("log", "--format=%H", "--", queue).split()))
        for rev, text in zip(revisions, historical_blobs(f'{rev}:{queue}' for rev in revisions), strict=True):
            for n in booked(text):
                ever.setdefault(n, rev)
            # The paren form is too loose to say a number LEFT — the older
            # lessons list numbered itself `(4)`, and a frame count in
            # parens is not an item — but it is exactly loose enough to
            # say a number was ever WRITTEN, which is all the phantom
            # check below asks.
            ever_any |= parens(text)
        current = (ROOT / queue).read_text()
        # The working tree is a revision too: a number booked in this very
        # edit is not a phantom, and the guard runs before the commit.
        for n in booked(current):
            ever.setdefault(n, "worktree")
        ever_any |= parens(current)
        # An item is still live if a queue file books it or refers to it
        # as `(N)` — the compressed form a finished-but-not-closed row
        # takes — including the compound forms the residue rows use,
        # `(105/45)` and `(88, 72)`, where one parenthesis carries several.
        live |= booked(current)
        # `(N)` and the slash-compound `(105/45)` only: item 279 found the
        # older `[\d/,\s]+` group pulling 7 and 11 out of "off by (11,7)"
        # and booking both. A comma form was never used for items.
        live |= parens(current)
        refs = references(current)
        live |= refs
        referenced |= refs

    journal = JOURNAL.read_text()
    by_item = {}
    if JOURNAL_DIR.is_dir():
        for f in sorted(JOURNAL_DIR.glob("*.md")):
            body = f.read_text()
            journal += "\n" + body
            m = re.search(r"-item-(\d+)\.md$", f.name)
            if m:
                by_item[int(m.group(1))] = by_item.get(int(m.group(1)), "") + "\n" + body

    # The parked file's last revision: what it held live then rests there.
    # `ARCHIVE_REV` is None only in an authored fixture, which holds a queue
    # and no history of ours; in this repository a missing archive fails.
    if ARCHIVE_REV is None:
        parked = ""
    else:
        try:
            parked = git("show", "%s:%s" % (ARCHIVE_REV, ARCHIVE_PATH))
        except subprocess.CalledProcessError:
            print("FAIL: the parked file's archive, %s:%s, is not in this repository's "
                  "history — the guard cannot account for what it held" % (ARCHIVE_REV[:8], ARCHIVE_PATH))
            return 1
    # Every form that made a number live while the file stood: a booking,
    # a `(N)`, and a reference to another item.
    archived = booked(parked) | parens(parked) | references(parked)
    ever_any |= archived
    index_text = ARCHIVE_INDEX.read_text() if ARCHIVE_INDEX.exists() else ""
    index_rows = len(re.findall(r"^- \(", index_text, re.M))
    queue_text = (ROOT / QUEUES[0]).read_text()
    returned = []
    if (ROOT / ARCHIVE_PATH).exists():
        returned.append("%s is back in the tree" % ARCHIVE_PATH)
    if "Fable backlog:" in queue_text:
        returned.append("%s counts a `Fable backlog:` again" % QUEUES[0])
    if ARCHIVE_REV is not None and (index_rows > ARCHIVE_ROWS or not index_rows):
        returned.append("%s holds %d rows; it was made with %d and may only fall"
                        % (ARCHIVE_INDEX.relative_to(ROOT), index_rows, ARCHIVE_ROWS))
    lost_parks = unresolved_parks(cited_parks(queue_text), index_text, by_item)
    # `- **N** <disposition> — …`. Three dispositions account for a number
    # and let it rest: `landed` (the work is in the tree, and the line says
    # where), `dropped` (retired on purpose, with the reason), `unverified`
    # (retired before this ledger and not audited — honest, and a debt).
    #
    # `not-landed` is a promise rather than a pardon: the work was lost, so
    # the number must be **live in the queue again**, and a `not-landed`
    # line with no queue entry behind it fails. That is what stops this
    # file from becoming the place items go to die quietly — the exact
    # failure it was written about.
    #
    # `re-booked` is the same row after the promise is kept: history, kept
    # for the reader, accounting for nothing. The item is an ordinary queue
    # entry now and owes the journal a story like any other.
    ledger_text = LEDGER.read_text() if LEDGER.exists() else ""
    ledger = {
        int(n): d
        for n, d in re.findall(
            r"^- \*\*(%s)\*\* (landed|dropped|unverified|not-landed|re-booked)\b" % N,
            ledger_text,
            re.M,
        )
    }
    ledgered = {n for n, d in ledger.items() if d in ("landed", "dropped", "unverified")}
    owed = sorted(
        n for n, d in ledger.items() if d == "not-landed" and n not in live and n not in archived
    )

    named = named_in(journal)

    # A machine without the archive cannot see a take; it still holds the
    # queue to the sections.
    on_disk = (lambda n: (GOLDEN / ("run%d" % n)).is_dir()) if GOLDEN.is_dir() else None
    unfiled, made = unfiled_runs(queue_text, RUNS.read_text() if RUNS.exists() else "", on_disk)

    silent = [
        n
        for n in sorted(ever)
        if n not in live and n not in named and n not in ledgered and n not in archived
    ]
    stale = sorted(n for n, d in ledger.items() if d != "re-booked" and n in live)
    phantom = sorted(n for n in referenced if n not in ever and n not in ever_any)

    print(
        "queue ledger: %d numbers ever booked, %d live, %d ledgered, %d archived"
        % (len(ever), len(live), len(ledgered), len(archived))
    )
    for n in stale:
        print("  note: %d is ledgered and live again — drop its ledger line" % n)
    for n in made:
        print("  note: run%d is said to come and its directory stands in the archive — "
              "whoever took it files it, and the queue then names it as made" % n)

    if silent:
        print()
        print("FAIL: these numbers left docs/QUEUE.md in silence —")
        print("      not booked, not named in docs/JOURNAL.md as `item N`,")
        print("      and not in docs/audit/queue-ledger.md:")
        for n in silent:
            print("  %4d   last booked in %s" % (n, ever[n][:8]))
        print()
        print("Either the work landed (name it in the journal), or it did not")
        print("(re-book it in the queue), or it was dropped on purpose (say so")
        print("in the ledger, with the reason). A deletion is a claim.")

    if owed:
        print()
        print("FAIL: the ledger calls these `not-landed`, and the queue does")
        print("      not book them. A lost item is owed a queue entry, not a")
        print("      ledger line: re-book it, or change what the ledger says.")
        for n in owed:
            print("  %4d" % n)

    if phantom:
        print()
        print("FAIL: the queue refers to these numbers and none was ever booked —")
        print("      a dependency on an item that does not exist (item 304, 2026-09-17):")
        for n in phantom:
            print("  %4d" % n)
        print()
        print("Book it in docs/QUEUE.md, or say which item is meant. A number")
        print("is a claim that an item exists.")

    if returned:
        print()
        print("FAIL: there is no parked file (docs/DECISIONS.md entry 125) —")
        for line in returned:
            print("  " + line)
        print()
        print("A finding that names no score is written in the journal file of")
        print("the item that found it, under `## Parked`; nothing is appended to")
        print("a backlog, and the archive's index only loses rows.")

    if lost_parks:
        print()
        print("FAIL: the queue cites these parked ids and none is written down —")
        print("      not a row of docs/audit/parked-archive.md, and not in the")
        print("      journal file of the item the id names:")
        for ident in lost_parks:
            print("  %s   expected in docs/journal/*-item-%s.md" % (ident, re.match(r"\d+", ident).group()))

    if unfiled:
        print()
        print("FAIL: the queue names these runs and docs/RUNS.md does not file them —")
        print("      `brief.py` refuses a note that names one, so the next lane's brief")
        print("      stops on it (the passes of 2026-12-16 and 2026-12-17):")
        for n in unfiled:
            print("  run%d   named as made, and docs/RUNS.md holds no `## run%d` section" % (n, n))
        print()
        print("Whoever took a run files it: a `## runN — …` section with the file, the")
        print("launch, the exit and what the take holds. A run not yet taken is said so")
        print("where it is named (`runN reserved`, `the next run N`).")

    return 1 if (silent or owed or phantom or returned or lost_parks or unfiled) else 0


if __name__ == "__main__":
    sys.exit(main())
