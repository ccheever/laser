#!/usr/bin/env bash
set -euo pipefail
dir=$(cd "$(dirname "$0")" && pwd)
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
work=$(mktemp -d "$TMPDIR/migrate.XXXXXXXX")
echo "$work"
cd "$work"
python3 "$dir/../oracle/join.py" . lex tree members cursor migrate
python3 "$dir/oracle/focus.py" joined.lsrk --abi >migration.lsrk
"$LASER" verify migration.lsrk --lean --target=native64 >verify.log
grep 'LEAN ' verify.log
"$LASER" build migration.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libmigration.a >native.log
"$LASER" build migration.lsrk --lean --release --target=wasm32 >wasm.log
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
source "$dir/oracle/observe.sh"
python3 "$dir/oracle/replay.py"
"$LASER" test replay.lsrk --json >test.json
sed '/^  if cs_p_exact_id/s/syntax-legacy-enum/syntax-legacy-enumx/' replay.lsrk >mutant.lsrk
if "$LASER" test mutant.lsrk --json >bad.json; then exit 1; fi
python3 "$dir/oracle/evidence.py" "$dir"
