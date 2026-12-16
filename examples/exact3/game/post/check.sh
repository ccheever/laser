#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR"
export W=$(mktemp -d "$CARGO_TARGET_DIR/post.XXXXXX")
export TMPDIR=$W PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
echo "$W"
for file in vendor/base/libm/*; do cmp "$file" "../../base/snapshot/006/libm/${file##*/}"; done
echo "libm snapshot 006"
cat vendor/base/libm/*.lsrk $(cat modules) >"$W/post.lsrk"
"$LASER" verify "$W/post.lsrk" --lean --json >"$W/lean"
"$LASER" build "$W/post.lsrk" --release --lean --emit-abi "$W/abi" --static-lib "$W/libgp.a"
"$LASER" build "$W/post.lsrk" --release --lean --target=wasm32 -o "$W/post.wasm"
if [[ ${1:-} == build ]]; then exit; fi
: "${RUST_TREE:?}" "${EXACT3_PIN:?}"
(cd "$RUST_TREE/game"; cargo build -p exact-game-post --lib --offline --locked --release --message-format=json) | python3 oracle/deps.py >"$W/args"
rust=(rustc -O --edition=2021 "@$W/args")
if [[ ${1:-} == bench ]]; then
    "${rust[@]}" oracle/bench.rs -L "$W" -lstatic=gp -o "$W/bench"
    if [[ $(uname) == Darwin ]]; then /usr/bin/time -l "$W/bench"; else /usr/bin/time -v "$W/bench"; fi
    exit
fi
python3 oracle/canonical.py >"$W/canonical.rs"
"${rust[@]}" oracle/reference.rs -o "$W/ref"
"$W/ref" >"$W/vectors"
if [[ ${1:-} == record ]]; then cp "$W/vectors" oracle/vectors; fi
cmp oracle/vectors "$W/vectors"
python3 oracle/replay.py >"$W/replay"
cat "$W/post.lsrk" oracle/private.lsrk "$W/replay" >"$W/test.lsrk"
"$LASER" test "$W/test.lsrk" --json | tee "$W/test"
sed 's/(2\.51\*x)/(2.61*x)/' "$W/test.lsrk" >"$W/bad.lsrk"
if "$LASER" test "$W/bad.lsrk" --json >"$W/bad"; then exit 1; fi
python3 oracle/evidence.py
