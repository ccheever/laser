#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export LASER_CACHE_DIR CARGO_TARGET_DIR
export TMPDIR="$CARGO_TARGET_DIR/members" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
here=$(mktemp -d "$TMPDIR/run.XXXXXXXX")
echo "$here"
if [[ -n ${RUST_TREE:-} ]]; then RUST_TREE=$(cd "$RUST_TREE" && pwd); export RUST_TREE; fi
cd "$here"
python3 "$src/oracle/base.py" | tee base.log
python3 "$src/../oracle/join.py" . lex members
if [[ ${1:-} == sweep ]]; then
    python3 "$src/oracle/replay.py" > replay.lsrk
    CS_FRESH=1 bash "$src/oracle/sweep.sh" tool idioms params test_steps anatomy members payload
    exit 0
fi
if [[ ${1:-} != build ]]; then
    rustc --version > rustc.txt
    printf '%s\n' "${K_PIN:?}" > compiler.txt
    python3 -c 'import hashlib,os,pathlib; print(hashlib.sha256(pathlib.Path(os.environ["LASER"]).read_bytes()).hexdigest())' > laser.sha256
fi
"$LASER" verify joined.lsrk --target=native64 --lean > verify.log
grep 'LEAN CHECKED' verify.log
"$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libmembers.a" > native.log
"$LASER" build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_tool_derive -o members.wasm > wasm.log
if [[ ${1:-} == build ]]; then exit 0; fi
: "${RUST_TREE:?}"
if [[ $# != 0 && $1 != bench ]]; then echo "usage: ./check.sh [build|bench|sweep]" >&2; exit 2; fi
python3 "$src/oracle/workspace.py"
(cd work && cargo build --offline --locked --release -p contract-syntax --message-format=json) > release.json
source "$src/oracle/link.sh"
export CS_LAYOUTS="$here/layouts.rs"
python3 "$src/oracle/fixtures.py" > "$CS_LAYOUTS"
python3 "$src/oracle/driver.py" release vectors vectors --cfg trace --extern "members_ffi=$here/libmembers.rlib"
python3 "$src/oracle/driver.py" release generated generated --extern "members_ffi=$here/libmembers.rlib" -L "$here"
./generated | tee generated.log
source "$src/oracle/stream.sh"
python3 "$src/oracle/harvest.py" setup
export CS_CAPTURE="$here/capture.tsv" RUST_TEST_THREADS=2
(cd work && cargo test --offline --locked -p contract-syntax) >harvest.log 2>&1 || { tail -60 harvest.log; exit 1; }
unset CS_CAPTURE
python3 "$src/oracle/harvest.py" collect | tee harvest.txt
CS_ROUTES=stock.routes ./vectors > answers.tsv 2>layouts.log || { cat layouts.log; exit 1; }
cat layouts.log
python3 "$src/oracle/pack.py"
python3 "$src/oracle/replay.py" > replay.lsrk
cat joined.lsrk "$src/tests.lsrk" "$src/oracle/replay.lsrk" replay.lsrk > cases.lsrk
"$LASER" test cases.lsrk 2>&1 | tee parity.log
source "$src/oracle/wasm.sh"
python3 "$src/oracle/negative.py" | tee faults.txt
"$LASER" test negative.lsrk 2>&1 | tee negative.log
source "$src/oracle/adapter/run.sh"
bash "$src/oracle/sweep.sh" tool idioms params test_steps anatomy members payload | tee sweep.log
python3 "$src/oracle/evidence.py"
