#!/bin/bash
set -euo pipefail
out=$1
d=$(cd "$(dirname "$0")/../.." && pwd -P)
export GC_ABI="$out/abi/gc.rs" CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
export RUSTFLAGS="-Lnative=$out"
pin=$(node -p "require(process.env.RUST_TREE + '/package.json').packageManager.split('@')[1]")
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
bun --version > "$out/bun-version"
export RUSTUP_TOOLCHAIN=${GC_ADAPTER_TOOLCHAIN:-nightly}
rustc --version > "$out/adapter-version"
python3 "$d/../oracle/adapter/overlay.py" "$out"
python3 "$d/oracle/adapter/overlay.py" "$out"
cd "$out/integrated/game"
for package in exact-game-core exact-game-drift; do
    cargo test --offline --locked -p "$package" > "$out/$package.log" 2>&1 || {
        tail -65 "$out/$package.log"
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done
bash "$d/oracle/fixtures.sh" "$out" integrated
diff -qr "$out/stock-trace" "$out/integrated-trace"
