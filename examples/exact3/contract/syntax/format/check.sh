#!/usr/bin/env bash
set -euo pipefail
group=$(cd "$(dirname "$0")" && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/format.XXXXXXXX")
if [[ ${1:-} != build ]]; then
  : "${RUST_TREE:?}" "${EXACT3_PIN:?}"
  export RUST_TREE=$(cd "$RUST_TREE" && pwd)
fi
cd "$TMPDIR"
echo "$TMPDIR"
ulimit -c 0
unset FMT_BYPASS FMT_FILE
export FMT_GROUP="$group" FMT_WORK="$TMPDIR"
python3 "$group/../oracle/join.py" . lex tree
cp joined.lsrk prefix.lsrk
python3 "$group/../oracle/join.py" . lex tree format
cat "$group/../cursor/cst_build.lsrk" >>joined.lsrk
"$LASER" verify graph.lsrk --lean --target=native64 >verify.log
grep 'Lean-certified' verify.log
"$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi "$TMPDIR/abi" --static-lib "$TMPDIR/libfmt.a" >native.log
"$LASER" build graph.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_fmt_restore >wasm.log
if [[ ${1:-} == build ]]; then exit 0; fi
(cd "$RUST_TREE" && cargo build --release --offline --locked -p contract-syntax --message-format=json) >stock.json
python3 "$group/oracle/harvest.py"
cmp vectors.tsv "$group/oracle/vectors.tsv"
rustc --edition 2024 --crate-name format_ffi --crate-type rlib abi/joined.rs -O -L "$TMPDIR" -l static=fmt -o libformat_ffi.rlib
if [[ ${1:-} == bench ]]; then source "$group/oracle/bench.sh"; exit; fi
python3 "$group/oracle/replay.py" >vectors.lsrk
source "$group/oracle/adapter/run.sh"
source "$group/oracle/adapter/probe.sh"
source "$group/oracle/fuzz.sh"
python3 "$group/oracle/documents.py" >documents.lsrk
sed -n '1,5p' "$group/../lex/tests.lsrk" >fixture.lsrk
cat joined.lsrk vectors.lsrk documents.lsrk fixture.lsrk "$group/tests.lsrk" >cases.lsrk
"$LASER" test cases.lsrk --json --pilot-fuel 200000000 --native-timeout-ms 3600000 >test.json
bash "$group/oracle/wasm.sh" | tee wasm.result
python3 "$group/oracle/seeds.py"
if "$LASER" test fault.lsrk --json --pilot-fuel 200000000 --native-timeout-ms 3600000 >fault.json; then exit 1; else test "$?" = 1; fi
source "$group/oracle/adapter/bypass.sh"
python3 "$group/oracle/evidence.py"
echo "$TMPDIR/evidence.json"
if [[ ${1:-} == mutate ]]; then bash "$group/oracle/mutate.sh"; fi
