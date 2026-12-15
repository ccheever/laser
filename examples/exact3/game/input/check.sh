#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/oracle/env.sh"
if [[ ${1:-} == build ]]; then
    bash oracle/build.sh
    exit
fi
: "${RUST_TREE:?set RUST_TREE to the Exact3 checkout root}"
if [[ ${1:-} == bench ]]; then
    bash oracle/build.sh
    stock_artifacts release --release
    compile_oracle "$D/oracle/bench.rs" -lstatic=input -o "$W/bench"
    python3 oracle/bench.py
    exit
fi
CHECK_PIN=$(compiler_pin)
export CHECK_PIN
: "${EXACT3_PIN:?set EXACT3_PIN}"
export RUST_VERSION="$(cd "$R" && rustc --version)"
[[ $RUST_VERSION == "rustc 1.100.1 "* ]]
(cd "$R" && rustc --edition=2021 -O "$D/oracle/unicode.rs" -o "$W/unicode")
"$W/unicode" > "$W/tables.lsrk"
grep '^const BASE_' vendor/base/text.lsrk | cmp - "$W/tables.lsrk"
bash oracle/harvest.sh
cmp "$W/vectors.json" oracle/vectors.json
cmp "$W/manifest.json" oracle/manifest.json
gzip -dc oracle/vectors.lsrk.gz | cmp - "$W/vectors.lsrk"
bash oracle/test.sh | tee "$W/parity.log"
python3 oracle/mutate.py | tee "$W/mutations.log"
bash oracle/build.sh
stock_artifacts release --release
"$LASER" verify "$W/input.lsrk" --lean --target=native64 > "$W/lean.log"
head -1 "$W/lean.log"
(cd "$R" && cargo test --offline --locked --release -p exact-game-input > "$W/stock-release.log")
"$LASER" build quantize.lsrk --target=native64 --release --lean --emit-abi "$W/q" --static-lib "$W/libq.a"
compile_oracle "$D/oracle/quantize.rs" -lstatic=q -o "$W/quantize"
"$W/quantize" | tee "$W/quantize.log"
bash oracle/integrate.sh
"$LASER" verify "$W/input.lsrk" --lean --target=wasm32 > "$W/lean-wasm.log"
"$LASER" build "$W/replay.lsrk" --target=wasm32 --lean --release --wasm-ld-arg '-zstack-size=4194304' -o "$W/check.wasm" | tee "$W/wasm-build.log"
node oracle/run.js "$W/check.wasm" | tee "$W/wasm-run.log"
test "$CHECK_PIN" = "$(compiler_pin)"
python3 oracle/evidence.py
