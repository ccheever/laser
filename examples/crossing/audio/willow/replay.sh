#!/bin/sh
# Run from willow. Use a new output directory on every run.
set -eu
export LASER_LEAN_CHECK="$PWD/../freeze/laser-lean-check" LASER_CACHE_DIR="$PWD/cache" TMPDIR="$PWD"
laser=../freeze/laser
run=$(mktemp -d "$PWD/replay.XXXXXX")
echo "$run"
for impl in native control
do
  source=history.lsrk
  if [ "$impl" = control ]; then source=control/history.lsrk; fi
  d="$run/$impl"
  "$laser" build "$source" --release --symbol-prefix willow_ --emit-abi "$d" --static-lib "$d/lib.a"
  clang -O3 -Wall -Wextra -I "$d" test.c "$d/lib.a" -o "$d/check"
  "$d/check" > "$d/bench.txt"
  head -n 4 "$d/bench.txt"
  nm -u "$d/lib.a" > "$d/undefined.txt"
  if grep -Eq '^[[:space:]]*_' "$d/undefined.txt"; then cat "$d/undefined.txt"; exit 1; fi
  otool -tvV "$d/check" > "$d/listing.txt"
done
awk '/^_willow_push:/{emit=1;next} /^_/{emit=0} emit' "$run/native/listing.txt" > "$run/push.txt"
for instr in smin.4s smax.4s
do
  test "$(grep -Fc "$instr" "$run/push.txt")" = 8
done
for instr in ldp stp
do
  test "$(grep -Ec "[[:space:]]$instr[[:space:]]+q" "$run/push.txt")" = 4
done
"$laser" query machine probes/bits.lsrk bits
reject() {
  pattern=$1
  shift
  if "$laser" "$@" > "$run/probe.txt" 2>&1; then echo "unexpected acceptance: $*"; exit 1; fi
  grep -F "$pattern" "$run/probe.txt"
}
for op in min max
do
  reject 'unsupported fixed instruction' query machine "probes/$op.lsrk" "${op}_lane"
  reject "unsupported Arm64 instruction s$op" query region control/history.lsrk "probes/$op.lsrm"
done
reject 'unsupported Arm64 instruction dup' query region control/history.lsrk probes/dup.lsrm
reject 'unsupported fixed instruction' build probes/min.lsrk --release --prove-asm --emit-abi "$run/forced" --static-lib "$run/forced/lib.a"
echo 'Willow replay passed'
