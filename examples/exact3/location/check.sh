#!/bin/bash
set -euo pipefail
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/location}/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/location"
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch"
export PYTHONDONTWRITEBYTECODE=1
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
mkdir -p "$S"
if [[ ${1:-} == bench ]]; then
  (cd "$LANE_ROOT/rust" && cargo build --offline --locked --release -p exact-location)
  bash oracle/build.sh
  bash oracle/link.sh bench
  /usr/bin/time -l "$S/bench"
  exit
fi
for name in rust debug build verify wasm wasm-run native-replay forced-replay test three mutations probe adapter forced harvest url; do : > "$S/$name.log"; done
trap 'python3 oracle/evidence.py "$?"' EXIT
(cd "$LANE_ROOT/rust" && cargo test --offline --locked --release -p exact-location) | tee "$S/rust.log"
(cd "$LANE_ROOT/rust" && cargo test --offline --locked -p exact-location) | tee "$S/debug.log"
fail=0
bash oracle/harvest.sh | tee "$S/harvest.log"
bash oracle/build.sh
"$LASER" verify "$S/location.lsrk" --target=native64 --lean > "$S/verify.log"
"$LASER" build "$S/location.lsrk" --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 --release --lean -o "$S/location.wasm" | tee "$S/wasm.log"
node oracle/wasm.js "$S/location.wasm" "$S/vectors.bin" | tee "$S/wasm-run.log" || fail=1
(cd "$S" && ./replay vectors.bin all) | tee "$S/native-replay.log" || fail=1
"$LASER" build "$S/location.lsrk" --target=native64 --release --lean --force-all-checks --emit-abi "$S/forced" > "$S/forced.log"
clang -std=c11 -ffp-contract=off -O0 -fsanitize=address,undefined -fno-sanitize-recover=all -I"$S/forced" "$S/forced/location.c" oracle/replay.c -o "$S/forced-check"
"$S/forced-check" "$S/vectors.bin" | tee "$S/forced-replay.log" || fail=1
"$LASER" test "$S/location.lsrk" --target=native64 | tee "$S/test.log" || fail=1
bash oracle/link.sh probe
"$S/probe" | tee "$S/probe.log" || fail=1
python3 oracle/three.py "${1:-focused}" | tee "$S/three.log" || fail=1
python3 oracle/mutate.py | tee "$S/mutations.log" || fail=1
bash oracle/adapter/check.sh 2>&1 | tee "$S/adapter.log" || fail=1
if [[ ${1:-focused} == focused && -z ${LOCATION_SEPARATE_URL_JOB:-} ]]; then
  python3 oracle/three.py url | tee "$S/url.log" || fail=1
fi
exit "$fail"
