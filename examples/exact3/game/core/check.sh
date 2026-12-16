#!/bin/bash
set -euo pipefail
# The oracle links Cargo-produced rlibs in separate rustc invocations.
export CARGO_PROFILE_RELEASE_LTO=false
# The unmodified game registration test checks its Bun version.
if [[ -x ${HOME:-}/.bun-1.4.5/bin/bun ]]; then
    export PATH="$HOME/.bun-1.4.5/bin:$PATH"
fi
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
# Groups pass the top-level libexact_game_core.rlib to rustc with a
# dependency search path from Cargo's JSON. Another profile can replace
# that link between the build and a later probe. Share only within this run.
export CARGO_TARGET_DIR="$out/cargo"
mkdir "$CARGO_TARGET_DIR"
echo "Results in $out"
if [[ ${1:-check} == bench ]]; then
    exec bash "$GC_ROOT/oracle/base/check.sh" "$out" bench
fi

source "$GC_ROOT/oracle/compiler.sh"
cd "$out"
record_compiler
python3 "$GC_ROOT/oracle/providers.py"
if [[ -n ${KPORT:-} && -f $KPORT/exact3-pin ]]; then
    cat "$KPORT/exact3-pin" > exact3-pin
else
    printf '%s\n' "${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}" > exact3-pin
fi
# An unsuccessful join must not hide independent failures in the groups.
failed=()
if ! bash "$GC_ROOT/oracle/build.sh" "$out"; then
    echo "Production build failed. See $out for diagnostics." >&2
    failed+=(joined)
fi
if [[ ${1:-check} == build ]]; then
    (( ${#failed[@]} == 0 )) || exit 1
    verify_compiler
    exit 0
fi
[[ -f checks ]] || exit 1
check_group() {
    local dir="$GC_ROOT/$1"
    if [[ $1 == schema ]]; then
        python3 "$GC_ROOT/oracle/schema.py" "$out" || return 1
        dir="$out/schema-tree/game/core/schema"
    fi
    cd "$dir" && bash check.sh
}
while IFS= read -r group; do
    echo "Checking $group"
    touch "$group.started"
    if (check_group "$group") > "$group-check.log" 2>&1 &&
       verify_compiler >> "$group-check.log" 2>&1 &&
       python3 "$GC_ROOT/oracle/base/receipts.py" "$group" >> "$group-check.log" 2>&1; then
        tail -10 "$group-check.log"
        echo "Passed $group"
    else
        tail -24 "$group-check.log" >&2
        echo "Failed $group. See $out/$group-check.log" >&2
        failed+=("$group")
    fi
done < checks
if [[ ${failed[0]:-} != joined ]]; then
    if ! bash "$GC_ROOT/oracle/base/check.sh" "$out" check; then
        failed+=(base)
    fi
fi
if (( ${#failed[@]} )); then
    echo "Checks failed: ${failed[*]}" >&2
    exit 1
fi
verify_compiler
if [[ -n ${KPORT:-} && -f $KPORT/exact3-pin ]]; then
    cmp exact3-pin "$KPORT/exact3-pin"
fi
python3 "$GC_ROOT/oracle/base/evidence.py"
python3 "$GC_ROOT/oracle/ledger.py" --receipts "$out/receipts" > verified.csv
cmp coverage.csv verified.csv
echo "Aggregate coverage in $out/coverage.csv"
