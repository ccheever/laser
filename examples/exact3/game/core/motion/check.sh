#!/usr/bin/env bash
set -euo pipefail
export here=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(realpath "$CARGO_TARGET_DIR") LASER_CACHE_DIR=$(realpath "$LASER_CACHE_DIR")
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/motion.XXXXXXXX") PYTHONDONTWRITEBYTECODE=1
echo "Results in $TMPDIR"
if [[ -f ${KPORT:-.}/compiler-pin ]]; then
    export compiler_pin=$(cat "$KPORT/compiler-pin")
else
    export compiler_pin=${COMPILER_PIN:-binary-sha256-$(sha256sum "$LASER" | cut -d" " -f1)}
fi
cd "$here"
cat ../vendor/game/data/text.lsrk vendor/math/{types,shader_fns,shaders/expand}.lsrk oracle/expand.lsrk > "$TMPDIR/expand.lsrk"
(cd "$TMPDIR"
 "$LASER" build expand.lsrk --lean --release --target=wasm32 -o expand.wasm
 node "$here/oracle/expand.mjs"
 cmp sampling.lsrk "$here/sampling.lsrk")
mapfile -t parts < join
cat "${parts[@]}" > "$TMPDIR/motion.lsrk"
cd "$TMPDIR"
for t in native64 wasm32; do
    "$LASER" verify motion.lsrk --lean --target="$t" --json > "$t.json"
done
"$LASER" build motion.lsrk --lean --release --emit-abi abi --static-lib libmotion.a
"$LASER" build motion.lsrk --lean --release --target=wasm32 -o motion.wasm
if [[ ${1:-} == build ]]; then exit 0; fi
source "$here/oracle/record.sh"
python3 "$here/oracle/bells.py" > bells.log 2>&1 &
bells=$!
python3 "$here/oracle/phase.py" > phases.log 2>&1 &
phases=$!
failed=0
python3 "$here/oracle/replay.py" | tee replay.log || failed=1
node "$here/oracle/wasm.mjs" | tee wasm.log || failed=1
python3 "$here/oracle/mutate.py" | tee mutations.log || failed=1
wait "$phases" || failed=1
cat phases.log
wait "$bells" || failed=1
cat bells.log
python3 "$here/oracle/edges.py" | tee edges.log || failed=1
bash "$here/oracle/adapter/test.sh"
(( failed == 0 )) || exit 1
python3 "$here/oracle/evidence.py"
