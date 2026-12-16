#!/bin/bash
set -euo pipefail
export CARGO_TARGET_DIR="$S/target"
here="$PWD/oracle/adapter"
export GA_HITS="$S/hits.log"
: >"$GA_HITS"
python3 oracle/hits.py record
clang -fPIC -std=c11 -O3 -ffp-contract=off -I"$S/abi" -c "$S/instrumented.c" -o "$S/instrumented.o"
if [[ ! -d "$S/overlay" ]]; then
    cp -a "$RUST_TREE" "$S/overlay"
fi
python3 "$here/overlay.py"
diff -r "$R/tests" "$S/overlay/game/asset/tests"
diff -r "$R/../clips" "$S/overlay/game/clips"
cd "$S/overlay/game"
# A second metadata value gives every overlay crate its own StableCrateId,
# so oracle/fuzz.rs can link the stock and the overlay crates together.
export RUSTFLAGS="-L$S -C metadata=k-overlay"
export RUSTDOCFLAGS="$RUSTFLAGS"
# Only the scratch asset facade needs const_eval_select. Keep the Cargo
# environment identical while building core and linking the bridge.
export RUSTC_BOOTSTRAP=exact_game_asset
cargo build --message-format=json --locked --offline -p exact-game-core >"$S/overlay.jsonl"
python3 "$here/../artifacts.py" overlay
libs=("@$S/overlay.args")
ar rcs "$S/libasset_instrumented.a" "$S/instrumented.o"
rustc --edition 2021 --crate-type rlib --crate-name ga_ffi -O "$here/bridge.rs" \
    "${libs[@]}" -L "native=$S" -l static=asset_instrumented -o "$S/libga_ffi.rlib"
# Retain only the upstream syntax parser. The declaration payload comes from K.
sed '/^    let mut consts =/,$d;s/^pub fn expand/fn expand/' "$R/../derive/src/assets.rs" >"$S/assets.rs"
cat "$here/assets.rs" >>"$S/assets.rs"
rustc --edition 2021 --crate-type proc-macro --crate-name ga_assets "$S/assets.rs" \
    --extern "ga_ffi=$S/libga_ffi.rlib" "${libs[@]}" "@$S/macro.args" -L "$S" \
    -o "$S/$(rustc --crate-type proc-macro --print file-names --crate-name ga_assets - </dev/null)"
for package in exact-game-asset exact-game-clips; do
    cargo test --locked --offline -p "$package" | tee "$S/$package.log"
done
rustc --edition 2021 "$here/example.rs" --extern "ga_ffi=$S/libga_ffi.rlib" \
    "${libs[@]}" -L "$S" -o "$S/example"
"$S/example" >"$S/example.log"
cp "$here/probe.rs" asset/examples/k_probe.rs
mkdir -p asset/examples/cases
cp "$here/cases/regressions.rs" asset/examples/cases/
cargo run --locked --offline -p exact-game-asset --example k_probe >"$S/probe.log"
diff -u "$S/stock-probe.log" "$S/probe.log"
python3 "$here/../hits.py" check
cargo build --message-format=json --locked --offline -p exact-game-asset >"$S/asset.jsonl"
python3 "$here/../artifacts.py" asset
rustc --edition=2021 "$here/dispatch.rs" "@$S/asset.args" -L "$S" -o "$S/dispatch"
env -u GA_HITS "$S/dispatch" >"$S/dispatch.log"
python3 "$here/../skip_check.py"
# R9 per entry: every entry's result changes with its K symbol's answer.
python3 "$here/../poison.py"
# R11: generated inputs through both crates in one process.
python3 "$here/../fuzzargs.py"
# Both crates are built with overflow checks; code Rust inlines into the
# fuzzer must keep them too.
rustc --edition=2021 -O -C overflow-checks=on "$here/../fuzz.rs" "@$S/fuzz.args" -o "$S/fuzz"
"$S/fuzz" "$S/vectors" "${FUZZ_CASES:-1000000}" "${FUZZ_SEED:-1}" | tee "$S/fuzz.log"
