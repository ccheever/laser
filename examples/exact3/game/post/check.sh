#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
# Optional reuse keeps Cargo's nested baked probe at the same path.
if [[ -n ${GP_REUSE_WORK:-} ]]; then
    [[ "$GP_REUSE_WORK" == "$CARGO_TARGET_DIR"/post.?????? && -d "$GP_REUSE_WORK" ]]
    export W="$GP_REUSE_WORK"
else
    export W=$(mktemp -d "$CARGO_TARGET_DIR/post.XXXXXX")
fi
export TMPDIR=$W PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
echo "$W"
snapshots=(../../base/snapshot/[0-9][0-9][0-9])
latest=$(printf '%s\n' "${snapshots[@]}" | tail -1)
for file in vendor/base/*.lsrk vendor/base/libm/*; do cmp "$file" "$latest/${file#vendor/base/}"; done
echo "base $latest"
for file in vendor/game/{core,data,render-core}/*.lsrk vendor/game/render-core/{schedule,keys}/*.lsrk; do
    cmp "$file" "../${file#vendor/game/}"
done
bash oracle/join.sh >"$W/post.lsrk"
"$LASER" verify "$W/post.lsrk" --lean --json >"$W/lean"
"$LASER" build "$W/post.lsrk" --release --lean --emit-abi "$W/abi" --static-lib "$W/libgp.a"
"$LASER" build "$W/post.lsrk" --release --lean --target=wasm32 -o "$W/post.wasm"
bash oracle/store.sh
bash oracle/stage.sh
if [[ ${1:-} == build ]]; then exit; fi
: "${RUST_TREE:?}" "${EXACT3_PIN:?}"
(cd "$RUST_TREE/game"; cargo build -p exact-game-post -p exact-game-2d -p exact-game-mesh --lib --offline --locked --release --message-format=json) | python3 oracle/deps.py >"$W/args"
rust=(rustc -O --edition=2021 "@$W/args")
if [[ ${1:-} == bench ]]; then
    "${rust[@]}" oracle/bench.rs -L "$W" -lstatic=gp -o "$W/bench"
    python3 - "$W/bench" <<'PYTIME'
import resource, subprocess, sys, time
t=time.monotonic()
subprocess.run([sys.argv[1]],check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print('elapsed_seconds',time.monotonic()-t,'peak_bytes',rss if sys.platform=='darwin' else rss*1024)
PYTIME
    exit
fi
export RUST_TREE=$(cd "$RUST_TREE" && pwd) CARGO_PKG_NAME=exact-game-post
python3 oracle/canonical.py >"$W/canonical.rs"
"${rust[@]}" oracle/reference.rs -o "$W/ref"
"$W/ref" >"$W/vectors" 2>"$W/deltas"
cat "$W/deltas"
cmp oracle/vectors "$W/vectors"
node oracle/wasm.mjs "$W/post.wasm" | tee "$W/wasm.json"
bash oracle/generated.sh 1000000
for f in owner blend; do GP_FILE=$f.lsrk bash oracle/fast.sh >"$W/fast-$f.json"; done
for f in builtins agx payload presets; do
    GP_FILE=$f python3 oracle/audit/quick.py all >"$W/quick-$f.json"
done
bash oracle/adapter/constants.sh
bash oracle/adapter/compare.sh
bash oracle/direct.sh
bash oracle/pass_test.sh abi >"$W/pass-test.json"
bash oracle/plans.sh
bash oracle/renderer.sh
bash oracle/adapter/skip.sh
bash oracle/trials.sh
bash oracle/refusals.sh
python3 oracle/evidence.py
if [[ ${1:-} != differential ]]; then
    status=0
    bash oracle/adapter/run.sh || status=$?
    python3 oracle/evidence.py "$status"
    exit "$status"
fi
