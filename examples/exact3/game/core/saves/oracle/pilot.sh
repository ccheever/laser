#!/bin/bash
# Called before kmutate. Its copies run the resulting executable.
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
out=$1
here=$(cd "$(dirname "$0")" && pwd -P)
root=$(cd "$here/../../../../../.." && pwd -P)
cargo build --manifest-path "$root/Cargo.toml" --target-dir "$out/pilot-target" \
    --offline --locked --release -p laser-pilot --message-format=json > "$out/pilot.jsonl"
python3 "$here/link.py" "$out/pilot.jsonl" laser_ir laser_syntax laser_pilot > "$out/pilot.libs"
libs=()
while IFS= read -r arg; do libs+=("$arg"); done < "$out/pilot.libs"
rustc --edition 2021 -O "${libs[@]}" "$here/pilot.rs" -o "$out/pilot"
