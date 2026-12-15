#!/usr/bin/env bash
source "${LANE_ROOT:?source lane-env.sh first}/lane-env.sh"
set -euo pipefail
export GM_PIN=$(cat "$KPORT/compiler-pin")
[[ "$GM_PIN" == "$K_PIN" ]]
cd "$(dirname "$0")"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/gpu" TMPDIR="$LANE_ROOT/scratch"
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$S/bin"
# Debian clang asks for a versioned linker. Use the installed rust-lld
# Wasm driver when the standalone binary is absent.
version=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$version" >/dev/null; then
    host=$(rustc -vV | sed -n 's/host: //p')
    ln -sfn "$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld/wasm-ld" "$S/bin/wasm-ld-$version"
fi
export PATH="$S/bin:$PATH"
cmp ../../base/snapshot/001/text.lsrk vendor/base/001/text.lsrk
while read -r file; do cat "$file.lsrk"; echo; done < order > "$S/gm.lsrk"
native() {
    "$LASER" build "$S/gm.lsrk" --target=native64 --release --lean --emit-abi "$S/abi" --static-lib "$S/libgm.a" > "$S/native.log"
    head -3 "$S/native.log"
}
if [[ ${1:-} == bench ]]; then
    native
    bash oracle/bench.sh
    exit
fi
if [[ -f evidence.json ]]; then mv evidence.json "$S/previous-evidence.json"; fi
cargo test --manifest-path "$R/Cargo.toml" --offline --locked --release -p exact-gpu-manifest -- --include-ignored | tee "$S/stock.log"
bash oracle/record.sh | tee "$S/record.log"
gzip -dc oracle/vectors.gz | cmp - "$S/vectors"
python3 oracle/vectors.py
python3 oracle/replay.py
"$LASER" test "$S/replay.lsrk" 2>&1 | tee "$S/replay.log"
bash oracle/pilot.sh | tee "$S/pilot.log"
"$LASER" verify "$S/gm.lsrk" --target=native64 --lean > "$S/verify.log"
native
rustc -O --edition 2024 oracle/compare.rs -L "$S" -lstatic=gm -o "$S/compare"
"$S/compare" | tee "$S/compare.log"
"$LASER" build "$S/gm.lsrk" --lean --target=native64 --release --force-all-checks --emit-abi "$S/forced" > "$S/forced.log"
clang -O0 -ffp-contract=off -fsanitize=address,undefined -fno-sanitize-recover=all -I"$S/forced" "$S/forced/gm.c" oracle/sanitize.c -o "$S/sanitize"
"$S/sanitize" < "$S/vectors" | tee "$S/sanitize.log"
python3 oracle/mutations.py | tee "$S/mutations.log"
bash oracle/integrate.sh 2>&1 | tee "$S/integration.log"
(cd "$S" && "$LASER" build gm.lsrk --target=wasm32 --release --lean --wasm-export laser_gm_call) | tee "$S/wasm.log"
node oracle/wasm.js | tee "$S/node.log"
[[ "$(cat "$KPORT/compiler-pin")" == "$GM_PIN" ]]
python3 oracle/evidence.py
