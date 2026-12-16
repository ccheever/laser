#!/usr/bin/env bash
set -euo pipefail
dir=$(cd "$(dirname "$0")" && pwd)
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE=$(cd "$RUST_TREE" && pwd); fi
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export TMPDIR="$CARGO_TARGET_DIR"
work=$(mktemp -d "$TMPDIR/migrate.XXXXXXXX")
echo "$work"
cd "$work"
python3 "$dir/../../../base/refresh.py" "$dir/../vendor/base"
python3 "$dir/../oracle/join.py" . lex tree members cursor migrate
python3 "$dir/oracle/focus.py" joined.lsrk --abi >migration.lsrk
"$LASER" verify migration.lsrk --lean --target=native64 >verify.log
grep 'LEAN ' verify.log
"$LASER" build migration.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libmigration.a >native.log
"$LASER" build migration.lsrk --lean --release --target=wasm32 >wasm.log
if [[ "$*" != bench ]]; then
    "$LASER" build graph.lsrk --lean --release --target=wasm32 >graph.log
fi
if [[ "$*" == build ]]; then exit; fi
(cd "$RUST_TREE" && cargo build --offline --locked --release -p contract-syntax --message-format=json) >artifacts.jsonl
python3 "$dir/oracle/artifacts.py" >args
deps=()
while IFS= read -r -d '' arg; do deps+=("$arg"); done <args
python3 "$dir/oracle/capture.py" >capture.rs
rustc --edition 2021 -C panic=abort capture.rs -O "${deps[@]}" -o capture
./capture >capture.log
cmp calls "$dir/oracle/calls"
cmp ids "$dir/oracle/ids"
if [[ "$*" != bench ]]; then
    source "$dir/oracle/observe.sh"
    python3 "$dir/oracle/prepare.py"
fi
python3 "$dir/oracle/install.py" adapter
rustc --edition 2021 --crate-type rlib --crate-name migration_ffi abi/migration.rs -O -L "$PWD" -l static=migration -o libmigration_ffi.rlib
source "$dir/oracle/compile.sh"
if [[ "$*" == bench ]]; then
    python3 "$dir/oracle/bench.py"
    exit
fi
./compare generate | tee generated
source "$dir/oracle/skip.sh"
python3 "$dir/oracle/replay.py"
"$LASER" test replay.lsrk --json --pilot-fuel 200000000 >test.json
node "$dir/oracle/wasm.js" migration.wasm | tee wasm.count
node "$dir/oracle/wasm.js" graph.wasm | tee graph.count
(source "$dir/oracle/adapter/run.sh") &
integration=$!
(source "$dir/oracle/mutate.sh") &
mutations=$!
rc=0
wait "$integration" || rc=1
wait "$mutations" || rc=1
if [[ $rc != 0 ]]; then exit "$rc"; fi
python3 "$dir/oracle/evidence.py" "$dir"
