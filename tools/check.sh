#!/bin/zsh
# Standalone Cargo work participates in the same host budget as release gates.
# Compiler jobs are bounded; the reservation is cooperative, not an OS CPU quota.
set -e
cd "$(dirname "$0")/.."
case "$1" in
  test|build|check|clippy|run|probe) ;;
  *) print -u2 'usage: zsh tools/check.sh {test|build|check|clippy|run} [Cargo arguments] | probe <example> [arguments]'; exit 2 ;;
esac
CHECK_COMMAND="$1"
shift
# `probe`: a built example (`print_ranges`, `score_recording`) on one slot and
# 4 GiB, where every Cargo line below takes eight slots of the host's twenty.
# A probe compiles nothing, and behind four lane gates the eight waited 2,536 s
# for a 46 s print (item 5148; DECISIONS 181 §3); item 5147 measured the binary
# at 1.8 GiB. The ceiling is enforced: a probe that outgrows it is killed, and
# `RON_PROBE_MIB` raises it. A binary older than a source of its own is another
# tree's answer and is refused; `zsh tools/check.sh build --release -p rondata
# --examples` builds it.
if [[ "$CHECK_COMMAND" == probe ]]; then
  name="${1:?usage: zsh tools/check.sh probe <example> [arguments]}"
  shift
  binary="target/release/examples/$name"
  build='zsh tools/check.sh build --release -p rondata --examples'
  [[ -x "$binary" ]] || { print -u2 "check.sh probe: no $binary; build it once: $build"; exit 2; }
  # What the binary was built from is Cargo's dep-info beside it, one line,
  # `<binary>: <source> …`. A source it does not name is not the binary's: a
  # test-only file newer than the example refused every probe, and the build
  # the refusal names had nothing to relink (items 5222 and 5232). With no
  # dep-info, any source under `crates` newer than the binary refuses.
  newer=""
  if [[ -f "$binary.d" ]]; then
    for dep in ${(z)"$(sed -e '1s/^[^:]*: //' "$binary.d")"}; do
      dep="${(Q)dep}"
      [[ "$dep" -nt "$binary" ]] && { newer="${dep#$PWD/}"; break; }
    done
  else
    newer="$(find crates -name '*.rs' -newer "$binary" -print -quit 2>/dev/null || true)"
  fi
  [[ -z "$newer" ]] || { print -u2 "check.sh probe: $binary is older than $newer; rebuild: $build"; exit 2; }
  # A Huge-map row's score holds its take whole: items 5173 and 5180 were
  # killed at the 4 GiB (exit 137), and the pass of 2026-12-11 read 3.7 GiB
  # resident on the twenty-first's row 45.
  mib=4096
  [[ "$name" == score_recording ]] && mib=8192
  exec python3 tools/resource_budget.py --cpu 1 --memory-mib "${RON_PROBE_MIB:-$mib}" -- "$binary" "$@"
fi
export CARGO_BUILD_JOBS=8
export RUST_TEST_THREADS=2
# **The last line of a Cargo run's output is `check exit <code>`**, the code
# this script exits with (the pass of 2026-12-23, second). A lane backgrounded
# `check.sh test …; echo exit $?` and the harness reported the `echo`'s 0
# (item 5587), as `gate_wait.sh` closed for gates. A log that does not end in
# it is a run still going, or one that was killed. On stderr: redirect both.
# `test` scales the execution timeout to the timed tests it selects, 1800 s the
# floor (item 3974: the whole rondata lib outran the fixed 1800 s).
SCALE=()
[[ "$CHECK_COMMAND" == test ]] && SCALE=(--test-count-timeout)
exec python3 tools/resource_budget.py --cpu 8 --memory-mib 32768 --exit-line check "${SCALE[@]}" -- \
  cargo "$CHECK_COMMAND" --jobs 8 "$@"
