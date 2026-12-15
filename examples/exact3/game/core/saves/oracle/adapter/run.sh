#!/bin/bash
set -euo pipefail
adapter=$(cd "$(dirname "$0")" && pwd -P)
out=$1
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
bun --version > "$out/bun-version"
export TMPDIR="$out"
export SAVES_ABI="$out/audit.rs" CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
export CARGO_ENCODED_RUSTFLAGS="-L$out" CARGO_ENCODED_RUSTDOCFLAGS="-L$out"
python3 "$adapter/overlay.py" "$out"
python3 "$adapter/bypass.py" instrument "$out"
export SAVES_LABELS="$out/labels.rs"
rustc --edition 2021 -Lnative="$out" -lstatic=saves "$adapter/labels.rs" -o "$out/labels"
"$out/labels" > "$SAVES_LABELS"
cd "$out/integrated/game"
for package in exact-game-core exact-game-drift; do
    cargo test --offline --locked -p "$package" > "$out/$package.log" 2>&1 || {
        tail -65 "$out/$package.log"
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done
cp "$adapter/../routes.rs" core/examples/saves_adoption.rs
cargo run --offline --locked --quiet -p exact-game-core --example saves_adoption > "$out/adoption.tsv"
cmp "$out/adoption.tsv" "$out/routes.tsv"
bash "$adapter/extra.sh" "$out" > "$out/extra.log" 2>&1 || {
    tail -65 "$out/extra.log"
    exit 1
}
grep '^test result:' "$out/extra.log"
python3 "$adapter/bypass.py" check "$out"
