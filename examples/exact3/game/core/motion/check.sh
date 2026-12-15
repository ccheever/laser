#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
export here=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P) LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd -P)
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/motion.XXXXXXXX") PYTHONDONTWRITEBYTECODE=1
echo "Results in $TMPDIR"
if [[ -n ${K_PIN:-} ]]; then
    export compiler_pin=$K_PIN
elif [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then
    export compiler_pin=$(cat "$KPORT/compiler-pin")
else
    export compiler_pin=${COMPILER_PIN:-}
    if [[ -z "$compiler_pin" ]]; then
        compiler_pin=$(git -C "$(dirname "$(command -v "$LASER")")" rev-parse HEAD 2>/dev/null || true)
    fi
fi
if [[ -n ${RUST_TREE:-} ]]; then RUST_TREE=$(cd "$RUST_TREE" && pwd -P); export RUST_TREE; fi
export compiler_sha256=$(python3 -c 'import hashlib,os,shutil; print(hashlib.sha256(open(shutil.which(os.environ["LASER"]), "rb").read()).hexdigest())')
cd "$here"
for dep in data/text.lsrk math/{types,shader_fns,shaders/expand}.lsrk math/shaders/mix.def; do
    cmp "vendor/$dep" "../../$dep"
done
python3 ../../../base/refresh.py vendor/base
{
    sed '/^\/\/ Case data/,$d' vendor/base/text.lsrk
    sed -n '/^pub fn gd_utf8(/,/^$/p' vendor/data/text.lsrk
    cat vendor/math/{types,shader_fns,shaders/expand}.lsrk oracle/expand.lsrk
} > "$TMPDIR/expand.lsrk"
(cd "$TMPDIR"
 "$LASER" build expand.lsrk --lean --release --target=wasm32 -o expand.wasm
 node "$here/oracle/expand.mjs"
 cmp sampling.lsrk "$here/sampling.lsrk")
parts=()
while IFS= read -r file; do parts+=("$file"); done < join
cat "${parts[@]}" > "$TMPDIR/motion.lsrk"
cd "$TMPDIR"
for t in native64 wasm32; do
    "$LASER" verify motion.lsrk --lean --target="$t" --json > "$t.json"
done
"$LASER" build motion.lsrk --lean --release --emit-abi abi --static-lib libmotion.a
"$LASER" build motion.lsrk --lean --release --target=wasm32 -o motion.wasm
if [[ ${1:-} == build ]]; then exit 0; fi
if [[ -z $compiler_pin && ${1:-} != bench ]]; then
    echo "Set COMPILER_PIN to the commit that built LASER" >&2
    exit 1
fi
: "${RUST_TREE:?}"
export CARGO_TARGET_DIR="$TMPDIR/reference-target"
source "$here/oracle/record.sh"
python3 "$here/oracle/audit.py" compare
python3 "$here/oracle/bells.py" > bells.log 2>&1 &
bells=$!
failed=0
python3 "$here/oracle/phase.py" > phases.log 2>&1 || failed=1
cat phases.log
python3 "$here/oracle/replay.py" | tee replay.log || failed=1
node "$here/oracle/wasm.mjs" | tee wasm.log || failed=1
python3 "$here/oracle/mutate.py" | tee mutations.log || failed=1
wait "$bells" || failed=1
cat bells.log
bash "$here/oracle/adapter/test.sh" > adapter.log 2>&1 &
adapter=$!
python3 "$here/oracle/audit.py" structure | tee structure.log || failed=1
python3 "$here/oracle/edges.py" | tee edges.log || failed=1
wait "$adapter" || failed=1
cat adapter.log
(( failed == 0 )) || exit 1
python3 "$here/oracle/evidence.py"
echo "Receipt in $TMPDIR/evidence.json"
