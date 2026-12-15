#!/bin/bash
set -euo pipefail
export E="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export PYTHONDONTWRITEBYTECODE=1
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
export LASER="$(command -v "$LASER")"
if [[ ${1:-check} != build && ${1:-check} != mutations ]]; then
    export RUST_TREE="$(realpath "${RUST_TREE:?}")"
fi
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/events.XXXXXXXX")"
echo "events scratch $TMPDIR"
if [[ ${1:-check} == mutations ]]; then
    exec python3 "$E/oracle/samples.py" "$TMPDIR/mutations"
fi
cd "$TMPDIR"
( cd "$E/.."; xargs cat < base/join; cd events; cat vendor/game/data/{reader,codec,shape}.lsrk; xargs cat < join ) > events.lsrk
cat "$E/commands.lsrk" >> events.lsrk
for target in native64 wasm32; do
    "$LASER" verify events.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build events.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libevents.a >build.log
"$LASER" build events.lsrk --lean --release --target=wasm32 -o events.wasm
[[ ${1:-check} == build ]] && exit 0
export EVENTS_ABI="$TMPDIR/abi/events.rs"
cd "$RUST_TREE/game"
cargo build --offline --locked --release -p exact-game-core --message-format=json >"$TMPDIR/cargo.jsonl"
mapfile -t libs < <(python3 -c 'import json,sys,os
for d in sorted({os.path.dirname(f) for j in map(json.loads,sys.stdin) for f in j.get("filenames",[])}):
    print("-Ldependency="+d)' <"$TMPDIR/cargo.jsonl")
compile_oracle() {
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
        "${libs[@]}" "$@"
}
if [[ ${1:-check} == bench ]]; then
    compile_oracle -Lnative="$TMPDIR" -lstatic=events "$E/oracle/bench.rs" -o "$TMPDIR/bench"
    "$TMPDIR/bench"
    source "$E/oracle/paired.sh"
    exit 0
fi
# One mutation worker leaves two Cargo workers and one replay worker.
python3 "$E/oracle/samples.py" "$TMPDIR/mutations" 1 &
samples=$!
cp "$E/oracle/topics.rs" "$TMPDIR"
sed 's@^//!@//@' core/tests/development_delivery.rs >"$TMPDIR/delivery.rs"
cp core/tests/input_tags.rs "$TMPDIR/tags.rs"
cp core/src/input/contacts.rs "$TMPDIR/contacts.rs"
compile_oracle --test --cfg exact_game_two_contacts "$TMPDIR/topics.rs" -o "$TMPDIR/topics"
cd "$TMPDIR"
./topics --include-ignored --nocapture --test-threads=1 >topics.log
bash "$E/oracle/harvest.sh"
bash "$E/oracle/queries.sh" "$TMPDIR/harvest-target"
( cd "$RUST_TREE/game"; compile_oracle -Lnative="$TMPDIR" -lstatic=events "$E/oracle/trace.rs" -o "$TMPDIR/trace" )
./trace | tee native.log
node "$E/oracle/wasm.mjs" | tee wasm.log
bash "$E/oracle/private.sh"
# Cargo has two workers in this lane. Run the independent three-arm
# mutation checks alongside the adapter, and require both exit codes.
bash "$E/oracle/adapter/test.sh" &
adapter=$!
replay_status=0
python3 -u "$E/oracle/check.py" || replay_status=$?
wait "$adapter"
if (( replay_status )); then exit "$replay_status"; fi
wait "$samples"
python3 "$E/oracle/evidence.py"
