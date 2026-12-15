#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export LASER_TREE=${LASER_TREE:-$(cd ../../../.. && pwd)}
export S="$CARGO_TARGET_DIR/gpu-manifest" PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$S"
mkdir -p "$S/bin"
while read -r file; do cat "$file.lsrk"; echo; done < order > "$S/gm.lsrk"
native() {
    "$LASER" build "$S/gm.lsrk" --target=native64 --release --lean --emit-abi "$S/abi" --static-lib "$S/libgm.a" > "$S/native.log"
    head -3 "$S/native.log"
}
if [[ ${1:-} == build ]]; then
    native
    exit
fi
export R="${RUST_TREE:?}/gpu"
export GM_PIN="${K_PIN:?}"
export GM_RUSTC="$(rustc --version)"
echo "Laser $GM_PIN, $GM_RUSTC"
grep -Eq "^channel *= *\"$(rustc --version | cut -d' ' -f2)\"" "$RUST_TREE/rust-toolchain.toml"
: "${EXACT3_PIN:?}"
if [[ ${1:-} == bench ]]; then
    native
    bash oracle/bench.sh
    exit
fi
# Debian clang asks for a versioned linker. Use the installed rust-lld
# Wasm driver when the standalone binary is absent.
version=$(clang -dumpversion | cut -d. -f1)
if [[ $(uname -s) == Linux ]] && ! command -v "wasm-ld-$version" >/dev/null; then
    host=$(rustc -vV | sed -n 's/host: //p')
    ln -sfn "$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld/wasm-ld" "$S/bin/wasm-ld-$version"
fi
export PATH="$S/bin:$PATH"
rustc -O --edition 2024 oracle/printable.rs -o "$S/printable"
"$S/printable" > "$S/escape-ranges"
python3 - <<'CHECK'
from pathlib import Path
import os
ranges=(Path(os.environ['S'])/'escape-ranges').read_text()
assert ranges and 'const GM_ESCAPES: Slice[u8]=b"'+ranges+'"' in Path('quote.lsrk').read_text()
CHECK
cargo test --manifest-path "$R/Cargo.toml" --offline --locked --release -p exact-gpu-manifest -- --include-ignored --nocapture --test-threads=1 2>&1 | tee "$S/stock.log"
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
bash oracle/scale.sh | tee "$S/scale.log"
python3 oracle/link.py "$S/gpu.jsonl" exact_gpu_manifest -O oracle/chunks.rs -L "$S" -lstatic=gm -o "$S/chunks"
"$S/chunks" | tee "$S/chunks.log"
python3 oracle/link.py "$S/gpu.jsonl" exact_gpu_manifest,exact_gpu_device --cfg sweep -O oracle/reference.rs -L "$S" -lstatic=gm -o "$S/sweep"
"$S/sweep" sweep | tee "$S/sweep.log"
bash oracle/runner.sh
python3 oracle/mutations.py | tee "$S/mutations.log"
bash oracle/integrate.sh 2>&1 | tee "$S/integration.log"
(cd "$S" && "$LASER" build gm.lsrk --target=wasm32 --release --lean --wasm-export laser_gm_call) | tee "$S/wasm.log"
node oracle/wasm.js | tee "$S/node.log"
python3 oracle/evidence.py
