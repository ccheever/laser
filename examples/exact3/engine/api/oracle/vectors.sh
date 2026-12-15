#!/usr/bin/env bash
set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
s="$LANE_ROOT/scratch"
export TMPDIR="$s"
export CARGO_TARGET_DIR="$s/stock"
export RUSTFLAGS='--cfg exact_native --cfg exact_typography --cfg exact_canvas_draw'
(cd "$LANE_ROOT/rust" && cargo build --offline --locked --release -p exact-engine-api -p exact-image-api -p exact-collection-door -p exact-collection-api -p exact-scene -p serde_json)
deps="$CARGO_TARGET_DIR/release"
args=()
for dir in "$deps"/build/*/*/out "$deps"/deps; do args+=(-L "dependency=$dir"); done
for lib in exact_engine_api exact_scene exact_image_api exact_collection_api exact_collection_door serde_json; do
    args+=(--extern "$lib=$deps/lib$lib.rlib")
done
"$(cd "$LANE_ROOT/rust" && rustup which rustc)" -Cpanic=abort --edition=2021 -O oracle/vectors.rs "${args[@]}" -o "$s/vectors"
cat "$s/default.calls" "$s/selected.calls" "$s/ignored.calls" | python3 oracle/shown.py | "$s/vectors" > "$s/answers"
cut -d' ' -f1 "$s/answers" | sort | uniq -c
