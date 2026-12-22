# The window's key answers, 2026-12-22

Direct branch `codex/client-fidelity`, off the pushed pass `d04576e9b`. The keypad implementation
belongs to 5525. No change here to `main.rs`, the simulation, the original install, or a capture.
[Specification](../CLIENT_INPUT.md#1137-the-expected-side-at-the-window-direct-branch-2026-12-22).

## What the count means

The previous comparison passed 310/310 and 293/293 on the published pass (`baseline.log`).
Reader C counted 202 of 310 outside two circular expectations. Counting the actual calls in
this checkout changes the starting figure. The two lists supply 58 quiet answers. There are
71 calls to the client's queue resolver, 30 for option 47 and 41 for 48, including 22 unit
upgrades. That leaves 181 outside these two shortcuts. Even those were not 181 packet
executions. The live comparison now has 308 original dispatches, 307 different entries and
301 returns. The remaining two presses reach group recall. Alt F3 goes to 27 twice.

The packet identifies a quiet route before the test asks what the client's binding does.
Every candidate is keyed by its entire stage. The upgrade stage uses fixed ages and nation
instead of searching for one on which the resolver succeeds. The installed handler receives
the offered types and chooses the upgrade. All 71 issued requests are compared, including
their counts, and all ten available encoded queue commands must also agree. Other commands
are decoded from the packet. P21 preserves the last command per order and its 25-field
comparison. The first cycle's type counts and camera movement come from matched casts.
The packet can seat seven units. It does not recreate a whole started game.

The decided comparison distinguishes 167 suppressed effects from 139 still acting or
remaining quiet. Save and load have their own state in the live and console passes.
Over the console, key-down alone gave 54 apparent differences (`focus2.log` with
`run1164.tsv`). Following with the supplied character through the original OnChar and
isolating save files gave 310/310, 123 reaching entries (`focus3.log`, `run6.tsv`).
The comparison leaves line editing to the console tests. The full byte matrix measures
delivery to the original handler. It does not claim the client supports all 2,048 inputs.

## Falsification

- The four message paths failed together on `d04576e9b` (`red.log`, exit 101). Keypad 4
  moved the anchor from (1636,29163) to (1567,29232). Chat kept `ab` instead of `ab46`.
  Ctrl keypad 1 stored no group. Decimal disbanded the unit. To repeat on that base,
  append the saved `keypad.rs` test to `driven/capture.rs` in a disposable checkout and
  run the client filter `keypad_message_paths` with `RON_KEY_TABLE=$a/run2.tsv`.
- With the new P32 expectations the first comparison failed 11/293 (`focus1.log`, exit
  101, `run4.tsv`). Ten were keypad stores. The eleventh was empty F1. Both selected
  the capital and jumped to it. Only the original dropped the pick and closed the page.
  The packet called reset before set_loc. With an empty slot, each of nobody, citizen 1
  and capital 2000 selected, both modes and both spot values, plain F1 hit reset 12/12,
  shift F1 0/12 (`f1.log`). This corrects the inference in §116.2. The client now clears
  the armed action and page on this path.
- With just that fix, the final reference still caught all four message paths, both
  unwanted Disband orders, two zoom effects instead of empty recalls and ten missing
  stores (`focus4.log`, exit 101). The four supplemental states also run on the packet.
  Decimal with ctrl selects the same idle citizen through entry 256, option 110. Only
  plain decimal (255, option 95) moves the camera in this state.
- **For 5525a.** In live and decided states, ctrl alt keypad + and − both reach −1 with
  no sound or exec. The main row reaches 51 and 53, plays 37 and calls exec(−1,−1,0).
  With alt alone the main row reaches 52/54 and the pad −1. Plain pairs give the same
  speed request. The recording test keeps the ctrl alt distinction. Mapping those
  physical keys in the client belongs with the owner of `main.rs`.

## Reproduction

The evidence directory below is local. The raw packet, inputs, answers and logs stay out of Git.
Use a new directory on every regeneration. No capture lock or staging is involved.

```sh
a=$HOME/ron-data/window-keys
export RON_INSTALL=$HOME/code/fun/attrition/game
packet=$HOME/ron-golden/run1164/map-7/frame-snapshot.bin
fresh=$(mktemp -d)
RON_KEY_CASES=$fresh/inputs zsh tools/check.sh test --release -p client --bin client packet_key_stimuli
cmp "$a/cases3" "$fresh/inputs"
uv run --locked --project tools/emu python tools/recomp/window_keys.py \
  "$RON_INSTALL" "$packet" "$fresh/inputs" "$fresh/press.tsv"
cmp "$a/run1164-press.tsv" "$fresh/press.tsv"
RON_KEY_TABLE=$fresh/press.tsv zsh tools/check.sh test --release -p client --bin client -- \
  driven::key_oracle:: driven::press:: driven::hotkeys:: keypad_message_paths --nocapture
```

The default file is `$a/run1164-press.tsv`, 7,377 rows. A named install requires the
file. The table reader checks its digest, shape and uniqueness. SHA-256
`26a0648aae86c2f7380ca1406f0f937b1554cceeb429948c328928d26c499061`.
Regeneration needs the local Unicorn environment. The sandboxed emulator failed
during CPU cache initialization. The runs used the same local environment outside it.

## Review owed

Blind review of the matched unit casts, stage inputs, message assumptions and translations
from recorded calls to UI effects remains open. Seven live, five decided and five console
routes stop after dispatch. Their subsequent UI effects remain provisional. No fidelity
inventory status changes. No simulation score, draw-stream or value delta is claimed.
Next on this branch are F12 across the lower panel and F11 across zoom levels.

## Branch checks

Fast-forwarded to the published 5525 dependency `790591169` after its eight steps passed.
It contains the commander's `193ca2ab3`. This is separate from booking or merging our branch.
Two generations of the 7,377 rows compared byte for byte. The older key-down file failed
the integrity check (exit 101, `stale.log`). On the combined branch all nine focused tests
passed (`combined.log`, exit 0). The four original failures cleared. P21 matched 308/308
deliverable presses, 167 decided gates and 139 continuing effects, plus 310/310 console
presses. P32 matched 293/293. The export still matched `cases3` byte for byte.

The first standalone guard exited 101 on two documentation checks. A literal 0x481
in the camera test collided with an unbuilt order constant. Restored the original
threshold expression `0x480 + 1`. The constant guard and client all-target Clippy
then passed. The other failure was 5525 still live alongside its journal. Took the
commander's booking at `2babc5ad8` by fast-forward. No change to the pins or guards.
The standalone `zsh tools/guard.sh --built` passed on the booked base (exit 0,
`guard-booked.log`). Required-fixture branch gate pending on this commit.

While the first branch gate waited for the shared lock, the commander's own gate
failed the ledger count format. Reproduced with
`cd tools/explore && python3 -m unittest test_ledger.Ledger.test_the_repository_s_ledger_states_the_count_the_tool_parses`.
Interrupted only the waiting branch process (exit 130, zero steps run,
`gate-7c72-window-keys-1222.log`). Merged the commander's one-line ledger fix
`e63dd7d8a`. The same test passed. No client or comparison changes.

## Required-fixture verdict

`dc13f8dd5`, frozen and clean. The branch gate exited 0. All nine steps passed.
The fixture audit counted 315,799 requests and zero missing fixtures. The clock
passed beside load. The library totals include 3,385 rondata, 3,254 sim and
608 client tests passed. The preceding queue for the shared lock took 1,309 s.

```sh
python3 tools/release_gate.py "$HOME/code/fun/attrition/game" --test-threads 4 --require-fixtures
```

Log under `~/Library/Caches/attrition/gates/gate-7c72-window-keys-1222b.log`.
The follow-up changes only this record and the direct branch handoff.
The integration owner's review and whole gate remain separate.
