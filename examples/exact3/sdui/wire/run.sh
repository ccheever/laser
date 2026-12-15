#!/bin/bash
source /home/ccheever/k-port/lanes/sdui-wire/lane-env.sh
set -euo pipefail
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
s="$TMPDIR"
r="$LANE_ROOT/rust/sdui/wire"
mkdir -p "$s/ref" "$s/abi"
sed -e "s|@WIRE@|$r|g" -e "s#@DIR@#$PWD#g" oracle/Cargo.in >"$s/ref/Cargo.toml"
cp oracle/Cargo.lock "$s/ref/"
cat vendor/base/text.lsrk vendor/engine/wire/budget.lsrk types.lsrk base.lsrk names.lsrk style_preset.lsrk style_ir.lsrk format.lsrk decimal.lsrk vocab.lsrk budget.lsrk codec_encode.lsrk codec.lsrk test_frames.lsrk tests.lsrk >"$s/wire.lsrk"
cd "$s"
"$LASER" test wire.lsrk
"$LASER" build wire.lsrk --release --lean --target=native64 --emit-abi abi --static-lib abi/libwire.a
cd ref
export RUSTFLAGS="-Lnative=$s/abi"
cargo test --release --locked --offline --test sdui_wire
cargo run --release --locked --offline --bin compare
cd "$s"
args=()
names=()
while read -r name; do
    names+=("laser_$name")
    args+=(--wasm-export "laser_$name")
done < <(sed -nE 's/^pub fn (test_sw_[a-z0-9_]+)\(.*/\1/p' wire.lsrk)
"$LASER" build wire.lsrk --release --lean --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=8388608 "${args[@]}"
node "$LANE_ROOT/laser/examples/exact3/sdui/wire/oracle/wasm.mjs" "${names[@]}"
