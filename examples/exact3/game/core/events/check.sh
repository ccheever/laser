#!/bin/bash
set -euo pipefail
export E="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)" LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
export LASER="$(command -v "$LASER")"
if [[ ${1:-check} != build && ${1:-check} != mutations ]]; then
    RUST_TREE="$(cd "${RUST_TREE:?}" && pwd -P)"
    export RUST_TREE
    # Prefer the tool on PATH. Also support a versioned BUN_INSTALL.
    pin=$(node -p "require(process.argv[1]).packageManager.split('@')[1]" "$RUST_TREE/package.json")
    install="${BUN_INSTALL:-$HOME/.bun}-$pin"
    if [[ $(bun --version 2>/dev/null || true) != "$pin" && -x "$install/bin/bun" ]]; then
        export PATH="$install/bin:$PATH"
    fi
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
compile_oracle() {
    python3 "$E/oracle/compile.py" "$TMPDIR/cargo.jsonl" "$@"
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
python3 "$E/oracle/grammar.py"
cp "$E/oracle/generated.rs" "$TMPDIR/"
compile_oracle --cfg exact_game_two_contacts -Lnative="$TMPDIR" -lstatic=events "$TMPDIR/generated.rs" -o "$TMPDIR/generated"
# The committed K corpus must be exactly what the pinned Rust answers now.
cp "$E/oracle/corpus.rs" "$TMPDIR/"
compile_oracle --cfg exact_game_two_contacts "$TMPDIR/corpus.rs" -o "$TMPDIR/corpus"
"$TMPDIR/corpus" >"$TMPDIR/corpus.lsrk"
cmp "$TMPDIR/corpus.lsrk" "$E/oracle/corpus.lsrk"
cd "$TMPDIR"
./generated | tee generated.log
./topics --include-ignored --nocapture --test-threads=1 >topics.log
bash "$E/oracle/harvest.sh"
bash "$E/oracle/queries.sh"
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
