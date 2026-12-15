#!/bin/bash
set -euo pipefail
export GC_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}"
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
export LASER="$(command -v "$LASER")" LASER_LEAN_CHECK="$(command -v "$LASER_LEAN_CHECK")"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export PYTHONDONTWRITEBYTECODE=1
case ${1:-check} in
    check|bench)
        : "${RUST_TREE:?point RUST_TREE at the Exact3 checkout}"
        export RUST_TREE="$(realpath "$RUST_TREE")"
        test -f "$RUST_TREE/game/core/Cargo.toml" ;;
    build) ;;
    *) echo "usage: ./check.sh [build|bench]" >&2; exit 2 ;;
esac
out=$(mktemp -d "$CARGO_TARGET_DIR/core.XXXXXXXX")
export TMPDIR="$out"
echo "Results in $out"
if [[ ${1:-check} == bench ]]; then
    exec bash "$GC_ROOT/oracle/base/check.sh" "$out" bench
fi

pin() {
    if [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then
        cat "$KPORT/compiler-pin"
    elif [[ -n ${COMPILER_PIN:-} ]]; then
        printf '%s\n' "$COMPILER_PIN"
    else
        printf 'binary-sha256-%s\n' "$(sha256sum "$LASER" | cut -d' ' -f1)"
    fi
}
cd "$out"
pin > compiler-pin
if [[ -n ${KPORT:-} && -f $KPORT/exact3-pin ]]; then
    cat "$KPORT/exact3-pin" > exact3-pin
else
    printf '%s\n' "${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}" > exact3-pin
fi
python3 "$GC_ROOT/oracle/join.py" "$out"
python3 "$GC_ROOT/oracle/imports.py" "$out"
cat locations
"$LASER" verify joined.lsrk --lean --target=native64 --json > joined-native64.json
"$LASER" build joined.lsrk --lean --release --target=native64 \
    --emit-abi combined --static-lib libjoined.a > joined-build.log
head -3 joined-build.log
"$LASER" verify joined.lsrk --lean --target=wasm32 --json > joined-wasm32.json
"$LASER" build joined.lsrk --lean --release --target=wasm32 -o joined.wasm
if [[ ${1:-check} == build ]]; then
    cmp compiler-pin <(pin)
    exit 0
fi
failed=()
while IFS= read -r group; do
    echo "Checking $group"
    if ! (cd "$GC_ROOT/$group" && bash check.sh) > "$group-check.log" 2>&1; then
        failed+=("$group")
    fi
    tail -10 "$group-check.log"
done < checks
bash "$GC_ROOT/oracle/base/check.sh" "$out" check
if (( ${#failed[@]} )); then
    echo "Group checks failed: ${failed[*]}" >&2
    exit 1
fi
cmp compiler-pin <(pin)
if [[ -n ${KPORT:-} && -f $KPORT/exact3-pin ]]; then
    cmp exact3-pin "$KPORT/exact3-pin"
fi
python3 "$GC_ROOT/oracle/base/evidence.py"
