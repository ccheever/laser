#!/usr/bin/env bash
set -euo pipefail
case "${1:-}" in
    ""|build|bench) ;;
    *) echo "usage: ./check.sh [build|bench]" >&2; exit 2 ;;
esac
group=$(cd "$(dirname "$0")" && pwd)
src=$(cd "$group/.." && pwd)
# External rustc consumers need native object code even on older Apple linkers.
export CARGO_PROFILE_RELEASE_LTO=off
export TMPDIR="$CARGO_TARGET_DIR/decl"
mkdir -p "$TMPDIR"
here=$(mktemp -d "$TMPDIR/check.XXXXXXXX")
echo "$here"
cd "$here"
python3 -B "$src/../../base/refresh.py" "$src/vendor/base" | tee base.log
python3 "$src/oracle/join.py" "$here" lex cursor members decl
if [[ -z ${1:-} ]]; then
    python3 "$group/oracle/seed_vectors.py"
    (here="$here/faults"; source "$group/oracle/mutate.sh") &
    faults=$!
fi
"$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi abi --static-lib "$here/libdecl.a" >build.log
"$LASER" build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_decl_clause --wasm-export laser_cs_decl_step --wasm-export laser_cs_decl_parse --wasm-export laser_cs_decl_query | tee wasm.log
if [[ ${1:-} == build ]]; then exit; fi
(cd "$RUST_TREE"; cargo build --offline --locked --release -p contract-syntax --message-format=json >"$here/artifacts.json")
python3 "$group/oracle/links.py" >links.sh
source links.sh
cp -R "$RUST_TREE/contract/syntax/src" lib
cp "$RUST_TREE/contract/syntax/tests/it/parse.rs" .
cat "$group/oracle/observe_edit.rs" >>lib/migrate.rs
cat "$group/oracle/probe.rs" "$group/oracle/capture.rs" >>lib/parser.rs
echo 'pub use parser::capture_clauses;' >>lib/lib.rs
rustc --edition 2024 --crate-name syntax_ffi --crate-type rlib abi/joined.rs -O -L "$here" -l static=decl -o libsyntax_ffi.rlib
opt=-Copt-level=2
if [[ ${1:-} == bench ]]; then opt=-O; fi
rustc --edition 2024 "$opt" -C panic=abort --crate-name cs_capture --crate-type rlib lib/lib.rs --extern "exact_motion=$motion" "${deps[@]}" -o libcs_capture.rlib
if [[ ${1:-} == bench ]]; then
    rustc --edition 2024 -O -C panic=abort "$group/oracle/bench.rs" "${deps[@]}" --extern "contract_syntax=$syntax" --extern cs_capture=libcs_capture.rlib --extern syntax_ffi=libsyntax_ffi.rlib -L "$here" -o bench
    ./bench
    exit
fi
rustc --edition 2024 -O -C panic=abort "$group/oracle/clauses.rs" "${deps[@]}" --extern "contract_syntax=$syntax" --extern cs_capture=libcs_capture.rlib -o clauses
./clauses
cmp clauses.bin "$group/oracle/clauses.bin"
python3 -c 'print("const CS_DECL_CASES: Slice[u8]=b\""+"".join("\\x%02x"%i for i in open("clauses.bin","rb").read())+"\"")' >cases.lsrk
python3 "$group/oracle/harvest.py" | tee harvest.log
source "$group/oracle/diff.sh"
(source "$group/oracle/generate.sh") &
generated=$!
python3 "$group/oracle/corpus.py" | tee corpus.log
python3 "$group/oracle/frozen.py"
DECL_LIMITS="$group/oracle/capacity.sha256" node "$group/oracle/wasm.js" | tee replay.log
cat joined.lsrk cases.lsrk "$group/oracle/replay.lsrk" vectors.lsrk >tests.lsrk
"$LASER" test tests.lsrk | tee test.log
python3 "$group/oracle/semantic.py" | tee semantic.log
source "$group/oracle/adapter/run.sh"
wait "$faults" || { tail -15 faults/mutations.log; exit 1; }
wait "$generated"
python3 "$group/oracle/evidence.py"
