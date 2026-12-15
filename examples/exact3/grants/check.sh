#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}"
S="$CARGO_TARGET_DIR/grants-check"
mkdir -p "$S"
S=$(cd "$S" && pwd -P)
export GR_WORK="$S" PYTHONDONTWRITEBYTECODE=1 TMPDIR="$S"
python3 oracle/base.py
if [[ $(uname) == Darwin && -z ${SDKROOT:-} ]]; then
    sdk=$(python3 oracle/env.py sdk)
    if [[ -n $sdk ]]; then export SDKROOT="$sdk"; fi
fi
case ${1:-all} in
    build|replay) ;;
    bench|all)
        : "${RUST_TREE:?}"
        GR_PIN=$(python3 oracle/env.py pin)
        GR_LASER_HASH=$(python3 oracle/env.py hash)
        export GR_PIN GR_LASER_HASH
        [[ $GR_PIN =~ ^[0-9a-f]{40}$ ]]
        if [[ ${1:-all} == bench ]]; then
            python3 oracle/prepare.py
        else
            (source oracle/collect.sh) 2>&1 | tee "$S/collect.log"
            python3 oracle/record.py
            (cd "$RUST_TREE" && cargo run --offline --locked --release \
                --manifest-path "$S/oracle/Cargo.toml" --bin grants-unicode > "$S/ucd.lsrk")
            cmp ucd.lsrk "$S/ucd.lsrk"
        fi ;;
    *) echo 'usage: ./check.sh [build|bench|replay]' >&2; exit 2 ;;
esac
python3 oracle/build.py
if [[ ${1:-all} == replay ]]; then exec "$LASER" test "$S/test.lsrk" --target=native64; fi
"$LASER" build "$S/grants.lsrk" --target=native64 --release --lean --emit-abi "$S/native" > "$S/build.log" 2>&1 || { head -40 "$S/build.log"; exit 1; }
head -3 "$S/build.log"
if [[ ${1:-all} == build ]]; then exit 0; fi
clang -std=c11 -ffp-contract=off -O3 -c "$S/native/grants.c" -o "$S/grants.o"
(
    cd "$RUST_TREE"
    cargo rustc --offline --locked --manifest-path "$S/oracle/Cargo.toml" --bin grants-oracle --release -- -C link-arg="$S/grants.o"
)
if [[ ${1:-all} == bench ]]; then
    python3 oracle/env.py bench "$CARGO_TARGET_DIR/release/grants-oracle" bench 2>&1 | tee "$S/bench.log"
    exit
fi
"$CARGO_TARGET_DIR/release/grants-oracle" | tee "$S/direct.log"
"$LASER" test "$S/test.lsrk" --target=native64 2>&1 | tee "$S/test.log"
python3 oracle/wasm.py 2>&1 | tee "$S/wasm.log"
"$LASER" verify "$S/grants.lsrk" --lean --target=native64 > "$S/lean.log" 2>&1 || { head -20 "$S/lean.log"; exit 1; }
grep 'LEAN CHECKED' "$S/lean.log"
python3 oracle/mutate.py | tee "$S/mutations.log"
(source oracle/adapter/test.sh) 2>&1 | tee "$S/adapter.log"
test "$GR_PIN" = "$(python3 oracle/env.py pin)"
test "$GR_LASER_HASH" = "$(python3 oracle/env.py hash)"
python3 oracle/evidence.py
