# Shared by the check, benchmark and standalone Rust probe.
set -euo pipefail
: "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}" "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"
mkdir -p "$CARGO_TARGET_DIR"
R=$(cd "$RUST_TREE" && pwd -P)
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
D="$CARGO_TARGET_DIR/svg-parse"
mkdir -p "$D/abi"
export CARGO_TARGET_DIR D R TMPDIR="$D"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
crate=$PWD
deps="$CARGO_TARGET_DIR/release"

build_reference() {
    (cd "$R" && cargo build --offline --locked --release -p exact-svg-parse)
}

compile_driver() {
    local driver=$1 f
    shift
    local search=()
    for f in "$deps"/build/*/*/out/*.rlib; do
        search+=(-L "dependency=${f%/*}")
    done
    # Select the same rust-toolchain as Cargo.
    (cd "$R" && rustc --edition 2024 -O -Cpanic=abort -Adead_code -Aunused_imports \
        "$crate/oracle/$driver.rs" -L "dependency=$deps/deps" "${search[@]}" \
        --extern "exact_svg_parse=$deps/libexact_svg_parse.rlib" \
        -L "native=$D/abi" "$@" -o "$D/$driver")
}

rust_schema() {
    local f
    for f in "$deps"/build/exact-svg-parse*/*/out/generated.rs "$deps"/build/exact-svg-parse*/out/generated.rs; do
        if [[ -f $f ]]; then printf '%s\n' "$f"; return; fi
    done
    return 1
}
