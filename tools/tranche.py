#!/usr/bin/env python3
"""tranche.py — a steering pass's table of a tranche's workers, from lore.

For each item, the worker's session in its lane well
(`…/.claude/worktrees/att-<item>`) is read through `lore trace --steps`
and reduced to the numbers a pass compares tranche to tranche:

  price      list USD, at the rate table of the day it is read
  requests   API requests
  peak       the deepest context of any request (input + cache read + cache
             write), in k tokens
  deep       the share of the price spent by requests above --deep k
  clock      first request to last, in minutes
  waiting    the minutes inside gaps longer than --gap seconds between
             consecutive requests — the machine's half of a landing
  on         what the last instruction before each gap was: a capture, a
             gate, a suite, the emulator or other — the same classes the
             nineteenth and twentieth passes read by hand

The nineteenth pass measured this shape once by hand, the twentieth
again by a scratch script, and the twenty-first is the third reach — so
it lives here (`CLAUDE.md`, "A probe shape reached for a third time
graduates into tools/"). Nothing here is inference: every number is a
transcript field `lore` already carries, folded.

    python3 tools/tranche.py 1214 1228 1243            # workers by item
    python3 tools/tranche.py --session 7ecd9b33        # one session by id
    python3 tools/tranche.py --json 1214 …             # the rows, for a table
    python3 tools/tranche.py --base 2249e2c0           # the tranche's Book commits, and the handoff's line

The classes are read off the Bash command's text, and `--show-gaps`
prints each gap with its command so a class can be checked by eye. An
`other:` line under a session names its `other` minutes' top three waited-call
heads (Loop 3996; at 10 minutes, or at the session's `gate` minutes and 2).
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from datetime import datetime
from pathlib import Path

WELL = "worktrees-att-{item}"

# What a worker waits on, by the last instruction before the gap. Order
# matters: a gate runs the suite, so the gate's own line is tested first.
CLASSES = [
    # The forty-first pass: a lane that backgrounded its gate and ended its
    # turn reads the log when the harness wakes it (`tail … gate2.log`,
    # `grep "Lane verdict" … gate.log`), and that read was the instruction
    # before the gap — ten lane gates of one tranche, 20–35 minutes each,
    # folded into `other` (15.7 of 32.4 minutes a session).
    ("gate", re.compile(r"release_gate\.py|gate\d*\.log|Lane verdict|Gate steps")),
    ("capture", re.compile(
        r"waitrun\.sh|unattended_capture|longtrace\.sh|startcapture\.sh|"
        r"viadriver|clickdriver\.sh|winelaunch|golden/.*\.sh|frame_snapshot|"
        r"chain\d*\.log|cap\w*\.log|pgrep.*capture|[Cc]apture run|Logs")),
    ("emulator", re.compile(r"callfn\.py|step4\.py|lift\.py")),
    # `check.sh test` is the budgeted `cargo test` (Loop 3996: 127.9 of the
    # seventy-third tranche's 220.1 `other` minutes were it, under this spelling).
    ("suite", re.compile(r"cargo (test|clippy|build|run)|check\.sh test|guard\.sh|offline_tests|memcap\.sh|mut\w*\.(sh|log)")),
    # A status line to the commander, then nothing: the wait is on whatever
    # the worker had backgrounded, and the message says which.
    ("status", re.compile(r'"to":"attrition"')),
    # A script in the job's tmp (parked 1421): the frame's own row for a
    # command the worktree guard refuses, so its text names no gate or
    # suite — `--show-gaps` reads the script's name.
    ("script", re.compile(r"(?:\$CLAUDE_JOB_DIR|jobs/[^/\s]+)/tmp/\S+\.(?:sh|py)\b")),
]


def classify(instruction: dict | None) -> str:
    if not instruction:
        return "other"
    # A fanned batch's subagents (1619: 56 of 63 minutes): the wait is on
    # the Agent tool, whatever its prompt says.
    if instruction.get("tool") == "Agent":
        return "subagent"
    text = instruction.get("input") or ""
    for name, rx in CLASSES:
        if rx.search(text):
            return name
    return "other"


# Loop 3996 (the seventy-third pass, DECISIONS 113 §1): `other` read 11.9
# minutes a session and named nothing. Its minutes are split by the waited
# call's head: a Bash command's first word with its env exports, `cd`s and
# assignments stripped (an interpreter keeps its script's basename), or a
# non-Bash tool's name.
INTERPRETERS = {"python3", "python", "zsh", "bash", "sh", "uv", "node", "bun", "swift"}
TASK_ID = re.compile(r"background with ID: (\w+)")
TASK_READ = re.compile(r"tasks/(\w+)\.output")


def head_of(instruction: dict | None) -> str:
    if not instruction:
        return "?"
    tool = instruction.get("tool") or "?"
    if tool != "Bash":
        return tool
    text = instruction.get("input") or ""
    try:
        command = json.loads(text).get("command", "")
    except (ValueError, AttributeError):
        # `lore trace --head 200` cuts the input mid-string: read the
        # command's prefix and its escapes by hand.
        m = re.match(r'\s*\{\s*"command"\s*:\s*"(.*)', text, re.S)
        command = m.group(1) if m else text
        command = re.sub(r'\\(["\\nt])', lambda e: {"n": "\n", "t": " "}.get(e.group(1), e.group(1)), command)
    for segment in re.split(r"\n|;|&&|\|\||\|", command):
        words = segment.split()
        while words and (re.match(r"^[A-Za-z_]\w*=", words[0])
                         or words[0] in ("env", "time", "nohup", "exec", "do", "then", "else", "{", "(")):
            words.pop(0)
        if not words or words[0] in ("export", "cd", "set", "source", ".", "unset",
                                     "for", "while", "until", "if", "elif", "done", "fi", "}", ")"):
            continue
        head = words[0].rsplit("/", 1)[-1]
        if head not in INTERPRETERS:
            return head
        rest = words[1:]
        if head == "uv" and rest[:1] == ["run"]:
            rest = rest[1:]
        while rest and rest[0].startswith("-") and rest[0] not in ("-", "-c", "-m"):
            rest = rest[1:]
        if not rest:
            return head
        if rest[0] == "-m" and len(rest) > 1:
            return f"{head} {rest[1]}"
        return f"{head} {rest[0].rsplit('/', 1)[-1]}"
    return "?"


def waited_call(pre: list[dict], wake: list[dict] = ()) -> dict | None:
    """The call a gap waited on. The backgrounded call whose output file
    (the harness's `tasks/<id>.output`) the wake's first calls read
    (6532f55d's 17.6 minutes were a suite launched in the background and
    the `cat` of its file the wake's first call; d9275b73 had `tail`ed the
    same file mid-run); else, within the last dozen calls before the wake,
    the newest backgrounded call whose output nothing read; else the last
    call."""
    for ins in wake[:3]:
        m = TASK_READ.search(ins.get("input") or "")
        if m:
            for launch in reversed(pre):
                n = TASK_ID.search(str(launch.get("result") or ""))
                if n and n.group(1) == m.group(1):
                    return launch
    window = pre[-12:]
    for k in range(len(window) - 1, -1, -1):
        m = TASK_ID.search(str(window[k].get("result") or ""))
        if m and not any(m.group(1) in (later.get("input") or "") for later in window[k + 1:]):
            return window[k]
    return window[-1] if window else None


RUNS = Path(__file__).resolve().parent.parent / "docs" / "RUNS.md"


def captures_of(item: int, runs_md: str) -> list[str]:
    """The captures a lane booked: `docs/RUNS.md`'s sections whose heading
    names `item <N>` (Loop 3352 — sixty-seven captures in one tranche and
    nobody counted them a landing)."""
    runs = []
    for line in runs_md.splitlines():
        if line.startswith("## ") and re.search(rf"\bitem {item}\b", line):
            m = re.match(r"## (run\d+[a-z]?)", line)
            if m:
                runs.append(m.group(1))
    return runs


def ts(s: str) -> datetime:
    return datetime.fromisoformat(s.replace("Z", "+00:00"))


def lore(*args: str) -> dict:
    out = subprocess.run(["lore", *args, "--format", "json"], capture_output=True, text=True, check=True)
    return json.loads(out.stdout)


def sessions_of(item: int) -> list[str]:
    d = lore("sessions", "--well", WELL.format(item=item), "--limit", "20")
    return [s["sessionId"] for s in d.get("sessions", [])]


def trace(session: str) -> dict:
    return lore("trace", session, "--steps", "--limit", "5000", "--head", "200")


def fold(tr: dict, gap_s: int, deep_k: int) -> dict:
    """Reduce one `lore trace --steps` to the row a pass reads."""
    requests: list[dict] = []
    instructions: list[dict] = []
    # The turn each request opened, by kind: a gap that ends at a `relay`
    # turn was a wait on another session's message (parked 1421: 1398's
    # 334 minutes for a commander's reply read as the suite).
    opened_by: dict[str, str] = {}
    for tx in tr.get("transactions", []):
        reqs = tx.get("requests")
        if isinstance(reqs, list):
            requests.extend(reqs)
            if reqs:
                opened_by[min(r["ts"] for r in reqs)] = tx.get("kind") or ""
        instructions.extend(tx.get("instructions") or [])
    requests.sort(key=lambda r: r["ts"])
    instructions.sort(key=lambda i: i["ts"])
    price = sum(r.get("listUsd", 0) for r in requests)
    contexts = [r.get("input", 0) + r.get("cacheRead", 0) + r.get("cacheWrite", 0) for r in requests]
    peak = max(contexts, default=0)
    deep = sum(r.get("listUsd", 0) for r, c in zip(requests, contexts) if c > deep_k * 1000)
    waiting = 0.0
    on: dict[str, float] = {}
    heads: dict[str, float] = {}
    gaps: list[tuple[str, float, str]] = []
    for a, b in zip(requests, requests[1:]):
        secs = (ts(b["ts"]) - ts(a["ts"])).total_seconds()
        if secs <= gap_s:
            continue
        # The gap follows an ended turn: the worker backgrounded something
        # and was re-invoked at its exit. The last instruction is usually a
        # read of that task's log, so the class is the nearest instruction
        # before the gap that names a gate, a capture, a suite or the
        # emulator — walked back a dozen instructions, no further.
        before = [ins for ins in instructions if ins["ts"] <= b["ts"]]
        last = before[-1] if before else None
        cls = "other"
        for ins in reversed(before[-12:]):
            c = classify(ins)
            if c != "other":
                cls = c
                break
        # A gap that ends at a relay turn was a wait on another session's
        # message — unless the wait was on the Agent tool: a subagent's
        # answer arrives as a relay too, and 3239's 85 minutes on five
        # subagents read as `message` (the forty-third pass).
        if opened_by.get(b["ts"]) == "relay" and cls != "subagent":
            cls = "message"
        waiting += secs / 60
        on[cls] = on.get(cls, 0.0) + secs / 60
        if cls == "other":
            # The waited call was issued before the wake: the wake's own
            # first call carries the wake request's ts and is not in it.
            pre = [ins for ins in before if ins["ts"] < b["ts"] and ins.get("requestId") != b.get("requestId")]
            wake = [ins for ins in instructions if ins["ts"] >= b["ts"]][:3]
            head = head_of(waited_call(pre, wake))
            heads[head] = heads.get(head, 0.0) + secs / 60
        gaps.append((a["ts"], secs / 60, (last or {}).get("input", "")[:120]))
    clock = (ts(requests[-1]["ts"]) - ts(requests[0]["ts"])).total_seconds() / 60 if requests else 0.0
    models = {}
    for r in requests:
        models[r.get("model", "?")] = models.get(r.get("model", "?"), 0) + 1
    return {
        "price": round(price, 2),
        "requests": len(requests),
        "peak_k": round(peak / 1000),
        "deep_share": round(deep / price, 2) if price else 0.0,
        "clock_min": round(clock, 1),
        "waiting_min": round(waiting, 1),
        "working_min": round(clock - waiting, 1),
        "on": {k: round(v, 1) for k, v in sorted(on.items(), key=lambda kv: -kv[1])},
        "other_heads": {k: round(v, 1) for k, v in sorted(heads.items(), key=lambda kv: -kv[1])},
        "models": models,
        "gaps": gaps,
    }


def other_heads_line(row: dict, floor: float = 10.0, top: int = 3) -> str | None:
    """The `other` class's top heads, one indented line under the session —
    printed when `other` reaches `floor` minutes, or reaches the session's
    `gate` minutes and 2 (the lane rule's blind spot is a class that stays
    unnamed above the gate's; Loop 3996)."""
    other = row["on"].get("other", 0.0)
    if not (other >= floor or (other >= 2.0 and other >= row["on"].get("gate", 0.0))):
        return None
    heads = list(row.get("other_heads", {}).items())[:top]
    return "         other: " + " · ".join(f"{k} {v}" for k, v in heads)


# A `, 19 of 20` after the items is the landing count, never an item (the
# sixty-ninth tranche's bookings).
# `Booking 4264 and 4263: …`, `Booking 4159r3a: …` and `Booking 4159's
# twelfth residue and 4274: …` are the forms of 2026-11-14 on; the list read
# none of the tranche's fifty bookings and its handoff line said 0 landings
# (the pass of 2026-11-15). An item is a number of four digits or more ahead
# of the subject's colon.
BOOK = re.compile(r"^Book(?:ing)? (\d[^:]*)")
BOOK_PLAIN = re.compile(r"^Book(?:ing)? (\d.*)")
# `QUEUE: book 4298 (the attack deal: …); 4313 minted` and `The drain of …:
# book 4313 (…)` are the forms of 2026-11-16's second tranche; the list read
# none of its twenty and the handoff line said 0 landings (the pass of
# 2026-11-16, third). There the items follow `: book`, outside every
# parenthesis and ahead of the first semicolon — a parenthesis holds frames
# and counts, and what follows the semicolon is minted or carried.
QUEUE_BOOK = re.compile(r"^[^:]*: book (\d.*)")
PARENTHESIS = re.compile(r"\([^()]*\)")
# A date's year is no item (`the drain of 2026-12-06`; the pass of 2026-12-06).
ITEM = re.compile(r"(?<![\w.])(\d{4,})(?:r\w+|[a-z]\d?)?(?!\w)(?! of\b)(?!-\d\d-\d\d)")


def booked_text(subject: str) -> str | None:
    """The part of a commit subject that names the items it booked, or
    None when the commit is no booking."""
    if m := BOOK_PLAIN.match(subject):
        # `Book 4424 (the sample's world 1716 → 2921: …); … booked as 4429`
        # and `Book 4417 (first act, no score: …) and 4419 (…); …` are the
        # forms of 2026-11-19: the first colon is inside a parenthesis, so
        # the list read the frames 1716 and 2921 as items (two wells months
        # old, priced into the handoff) and never reached 4419 or 4429 (the
        # pass of 2026-11-19, second). Parentheses go first, then what
        # follows the first semicolon, then what follows the colon.
        return re.split(r":", outside_parentheses(m.group(1)), maxsplit=1)[0]
    if m := QUEUE_BOOK.match(subject):
        return outside_parentheses(m.group(1))
    return None


def outside_parentheses(text: str) -> str:
    """`text` with every parenthesis taken out, up to its first semicolon
    or unclosed parenthesis."""
    while (stripped := PARENTHESIS.sub("", text)) != text:
        text = stripped
    return re.split(r"[;(]", text)[0]


def booked_items(subjects: list[str]) -> list[int]:
    """The items a tranche landed, off its commit subjects newest first
    (`subjects_since`): every
    item a `Book N` (or `QUEUE: book N`) commit names — `Book 3674 and 3690` is two landings
    (the fifty-ninth pass: two co-booked lanes, 25.54 USD and 164 waiting
    minutes, were missing from the drain's handoff line) — oldest first. A
    `Queue:` or `Merge` commit is not a landing (the fifty-fourth pass,
    Loop 3564). An item a booking only minted is counted once, where its
    own booking names it (Loop 3715, the sixtieth pass: `Book 3702 and
    3709` and then `Book 3709 and 3712` summed 3709's sessions twice, and
    the drain's line read 29 sessions where 23 had run)."""
    commits = [[int(n) for n in ITEM.findall(text)]
               for sub in subjects if (text := booked_text(sub)) is not None]
    seen: dict[int, None] = {}
    for items in commits[::-1]:
        for item in items:
            seen.pop(item, None)
            seen[item] = None
    return list(seen)


def subjects_since(base: str, cwd: str | None = None) -> list[str]:
    """Every commit subject after `base`, newest first. Never
    `--first-parent`: a lane that took the trunk into its branch and was
    merged as a fast-forward puts the driver's own bookings on the second
    parent, and the drain of 2026-12-10 read 16 of 23 landings that way
    (DECISIONS 182 §2). Only the driver writes a `Book N` subject."""
    return subprocess.run(["git", "log", "--format=%s", f"{base}..HEAD"], cwd=cwd,
                          capture_output=True, text=True, check=True).stdout.splitlines()


def handoff_line(rows: list[dict], deep_k: int) -> str:
    """The handoff's `For the pass` counts, from the table and never from
    memory (Loop 3564: one drain said "no red booking gate" over two, the
    next "one `DEEP`" over three): landings are the distinct items, a
    `DEEP` is an item whose session's context crossed --deep k, waiting and
    price are the table's totals a landing."""
    items = sorted({r["item"] for r in rows if r["item"]})
    deep = [(r["item"], r["peak_k"]) for r in rows if r["item"] and r["peak_k"] >= deep_k]
    n = len(items)
    words = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"]
    deep_s = ("no DEEP" if not deep else
              f"{words[len(deep)] if len(deep) < len(words) else len(deep)} DEEP ("
              + ", ".join(f"{i} at {k} k" for i, k in sorted(deep)) + ")")
    price = sum(r["price"] for r in rows)
    wait = sum(r["waiting_min"] for r in rows)
    return (f"handoff: {n} landing{'s' if n != 1 else ''} · {deep_s} · "
            f"{wait / max(n, 1):.1f} minutes waiting a landing · {price / max(n, 1):.2f} USD a landing "
            f"({price:.2f} over {len(rows)} session{'s' if len(rows) != 1 else ''})")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("items", nargs="*", type=int, help="item numbers; each names its lane well")
    ap.add_argument("--base", help="a commit; the items are the `Book N` first-parent commits since it, "
                    "and the handoff's line is printed last (Loop 3564)")
    ap.add_argument("--session", action="append", default=[], help="a session id or prefix, read directly")
    ap.add_argument("--gap", type=int, default=90, help="seconds; a longer gap between requests is waiting")
    ap.add_argument("--deep", type=int, default=300, help="k tokens; the context above which spend is 'deep'")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--show-gaps", action="store_true")
    args = ap.parse_args()

    rows = []
    runs_md = RUNS.read_text() if RUNS.exists() else ""
    if args.base:
        log = subjects_since(args.base)
        args.items = booked_items(log) + [i for i in args.items if i not in booked_items(log)]
    for item in args.items:
        sids = sessions_of(item)
        if not sids:
            print(f"{item}: no session in {WELL.format(item=item)}", file=sys.stderr)
            continue
        captures = captures_of(item, runs_md)
        for i, sid in enumerate(sids):
            rows.append({"item": item, "session": sid[:8], "captures": captures if i == 0 else [],
                         **fold(trace(sid), args.gap, args.deep)})
    for sid in args.session:
        rows.append({"item": None, "session": sid[:8], "captures": [], **fold(trace(sid), args.gap, args.deep)})

    if args.json:
        json.dump(rows, sys.stdout, indent=1)
        return 0

    print(f"{'item':>6} {'session':8} {'usd':>7} {'req':>4} {'peak_k':>6} {'deep':>5} {'clock':>6} {'work':>6} {'wait':>6} {'caps':>4}  on")
    for r in rows:
        on = " ".join(f"{k}={v}" for k, v in r["on"].items())
        caps = str(len(r["captures"])) if r["captures"] else ""
        print(f"{str(r['item'] or '-'):>6} {r['session']:8} {r['price']:7.2f} {r['requests']:4d} {r['peak_k']:6d} "
              f"{r['deep_share']:5.2f} {r['clock_min']:6.1f} {r['working_min']:6.1f} {r['waiting_min']:6.1f} {caps:>4}  {on}")
        if (heads_line := other_heads_line(r)) is not None:
            print(heads_line)
        if args.show_gaps:
            for at, mins, cmd in r["gaps"]:
                print(f"         {at[11:19]} {mins:6.1f}  {cmd}")
    if len(rows) > 1:
        n = len(rows)
        tot = lambda k: sum(r[k] for r in rows)  # noqa: E731
        on: dict[str, float] = {}
        for r in rows:
            for k, v in r["on"].items():
                on[k] = on.get(k, 0.0) + v
        print(f"{'mean':>6} {'':8} {tot('price')/n:7.2f} {tot('requests')/n:4.0f} {tot('peak_k')/n:6.0f} "
              f"{sum(r['deep_share']*r['price'] for r in rows)/max(tot('price'),1e-9):5.2f} "
              f"{tot('clock_min')/n:6.1f} {tot('working_min')/n:6.1f} {tot('waiting_min')/n:6.1f}  "
              + " ".join(f"{k}={v/n:.1f}" for k, v in sorted(on.items(), key=lambda kv: -kv[1])))
        print(f"{'total':>6} {'':8} {tot('price'):7.2f} {tot('requests'):4d} {max(r['peak_k'] for r in rows):6d} "
              f"{'':5} {tot('clock_min'):6.0f} {tot('working_min'):6.0f} {tot('waiting_min'):6.0f}")
        items = {r["item"] for r in rows if r["item"]}
        captures = sum(len(r["captures"]) for r in rows)
        if items:
            print(f"captures: {captures} over {len(items)} items — {captures / len(items):.1f} a landing "
                  f"(docs/RUNS.md sections naming the item; Loop 3352)")
    if args.base:
        print(handoff_line(rows, args.deep))
    return 0


if __name__ == "__main__":
    sys.exit(main())
