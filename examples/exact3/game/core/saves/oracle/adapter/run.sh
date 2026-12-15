#!/bin/bash
set -euo pipefail
adapter=$(cd "$(dirname "$0")" && pwd -P)
out=$1
# Prefer the caller's Bun. Some installations keep separate versions
# next to BUN_INSTALL, named for the Rust tree's packageManager pin.
version=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["packageManager"].split("@")[1])' "$RUST_TREE/package.json")
install=${BUN_INSTALL:-"$HOME/.bun"}
if [[ -n ${BUN:-} ]]; then
    export PATH="$(dirname "$BUN"):$PATH"
elif [[ $(bun --version 2>/dev/null || true) != "$version" && -x "$install-$version/bin/bun" ]]; then
    export PATH="$install-$version/bin:$PATH"
fi
bun --version > "$out/bun-version"
export TMPDIR="$out"
export SAVES_ABI="$out/audit.rs" CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
export CARGO_ENCODED_RUSTFLAGS="-L$out" CARGO_ENCODED_RUSTDOCFLAGS="-L$out"
python3 "$adapter/overlay.py" "$out"
python3 "$adapter/bypass.py" instrument "$out"
cd "$out/integrated/game"
cargo check --offline --locked --release -p exact-game-core --message-format=json > "$out/release.jsonl" 2> "$out/release.log" || {
    tail -65 "$out/release.log"
    tail -5 "$out/release.jsonl"
    exit 1
}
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
