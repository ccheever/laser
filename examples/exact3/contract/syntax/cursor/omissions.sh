#!/usr/bin/env bash
# Run after the cursor check. Use its untouched generated ABI and replay inputs.
set -euo pipefail
: "${RUST_TREE:?point RUST_TREE at the pinned Exact3 checkout}"
src=$(cd "$(dirname "$BASH_SOURCE")/.." && pwd)
probe="$src/cursor/oracle/omissions"
here=$(cd "${1:?pass the cursor work directory printed by check.sh}" && pwd)
test -s "$here/installed-matches.log"
export CARGO_TARGET_DIR=$(cd "$here/../.." && pwd)
source "$src/oracle/compile.sh"
audit=$(mktemp -d "$here/omissions.XXXXXXXX")
echo "$audit"
cd "$audit"
export TMPDIR="$audit"
unset CS_SKIP
ln -s "$here" checked
ln -s "$here/libsyntax.a" .
python3 -B "$probe/omit.py" inject
rustc --edition 2024 -O --crate-name syntax_ffi --crate-type rlib skip.rs \
    -L "$audit" -l static=syntax -o libsyntax_ffi.rlib
compile() {
    local name=$1 lib=$2 from=$3 driver=$4
    mkdir -p "$name"
    rustc --edition 2024 -C panic=abort --crate-name "$lib" --crate-type rlib \
        "$from/lib.rs" "${deps[@]}" --extern "exact_motion=$motion" -L "$audit" \
        --extern "syntax_ffi=$audit/libsyntax_ffi.rlib" -o "$name/lib$lib.rlib"
    rustc --edition 2024 -C panic=abort "$driver" "${deps[@]}" -L "$audit" \
        --extern "$lib=$name/lib$lib.rlib" -o "$name/run"
}
compile match cs_capture checked/match_probe/lib checked/match_probe/driver.rs
compile repair cs_repair checked/repair_probe/installed checked/repair_probe/driver.rs
echo 'fn main() { observe::parser::installed_observations() }' > driver.rs
for name in stock output; do
    from="$RUST_TREE/contract/syntax/src"
    if [[ $name == output ]]; then from=checked/work/contract/syntax/src; fi
    cp -R "$from" "$name"
    cat "$probe/outputs.rs" >> "$name/parser.rs"
    compile "$name" observe "$name" driver.rs
done
python3 -B "$probe/omit.py" compare | tee results.log
