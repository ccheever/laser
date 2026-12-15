#!/bin/bash
# Additional unmodified test binaries that need only core and save-check.
# The separate complete dependent suite is exact-game-drift.
set -euo pipefail
out=$1
adapter=$(cd "$(dirname "$0")" && pwd -P)
export TMPDIR="$out" SAVES_ABI="$out/abi/saves.rs"
export CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
export CARGO_ENCODED_RUSTFLAGS="-L$out" CARGO_ENCODED_RUSTDOCFLAGS="-L$out"
cd "$out/integrated/game"
cargo build --offline --locked --lib -p exact-game-save-check --message-format=json > "$out/extra.jsonl"
python3 "$adapter/../link.py" "$out/extra.jsonl" exact_game_core exact_game_save_check > "$out/extra-libs"
libs=()
while IFS= read -r arg; do libs+=("$arg"); done < "$out/extra-libs"
export CARGO_PKG_NAME=exact-game-save-check CARGO_MANIFEST_DIR="$PWD/save-check"
for name in argument_routes arguments content_headers default_codec delivery_layouts harness layouts malformed migrations registration report_fields; do
    echo "$name"
    rustc --test --edition=2021 -C overflow-checks=yes -C debug-assertions=yes -L "$out" "${libs[@]}" \
        "save-check/tests/$name.rs" -o "$out/extra_$name"
    "$out/extra_$name" --test-threads=1
done
