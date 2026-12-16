#!/usr/bin/env bash
set -euo pipefail
s="$EA_BUILD"
export TMPDIR="$s"
export CARGO_TARGET_DIR="$s/stock"
export RUSTFLAGS='--cfg exact_native --cfg exact_typography --cfg exact_canvas_draw'
(cd "$RUST_TREE" && cargo build --message-format=json --offline --locked --release -p exact-engine-api -p exact-image-api -p exact-collection-door -p exact-collection-api -p exact-scene -p serde_json) > "$s/vectors.artifacts"
python3 oracle/link.py vectors.artifacts vectors vectors exact_engine_api exact_scene exact_image_api exact_collection_api exact_collection_door serde_json
cat "$s/default.calls" "$s/selected.calls" "$s/ignored.calls" | python3 oracle/shown.py | "$s/vectors" > "$s/answers"
cut -d' ' -f1 "$s/answers" | sort | uniq -c
python3 oracle/link.py vectors.artifacts probe stock-probe exact_engine_api exact_scene serde_json
"$s/stock-probe" > "$s/probe.stock"
python3 oracle/link.py vectors.artifacts guard stock-guard exact_engine_api exact_collection_door
"$s/stock-guard" > "$s/guard.stock"
python3 oracle/link.py vectors.artifacts extra stock-extra exact_engine_api exact_image_api serde serde_json
"$s/stock-extra" > "$s/extra.stock"
python3 oracle/names.py
cmp "$s/names.lsrk" tests/names.lsrk
python3 oracle/fixtures.py
cmp "$s/fixtures.lsrk" tests/fixtures.lsrk
python3 oracle/inventory.py
cmp "$s/inventory_tests.lsrk" inventory_tests.lsrk
cmp "$s/receiver_tests.lsrk" receiver_tests.lsrk
