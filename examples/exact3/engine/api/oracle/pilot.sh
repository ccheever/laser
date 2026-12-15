#!/usr/bin/env bash
set -euo pipefail
src="$EA_BUILD/pilot-src"
target="$EA_BUILD/pilot-build"
mkdir -p "$src"
# Build against an unchanged export of the exact compiler commit.
repo="$(git -C "${LASER_SOURCE:-$(dirname "$(command -v "$LASER")")}" rev-parse --show-toplevel)"
git -C "$repo" archive HEAD Cargo.toml Cargo.lock crates std/fmt_bytes.lsr | tar -x -C "$src"
cargo build --message-format=json --offline --locked --release --target-dir "$target" --manifest-path "$src/Cargo.toml" -p laser-ir -p laser-pilot > "$EA_BUILD/pilot.artifacts"
python3 oracle/link.py pilot.artifacts pilot pilot laser_ir laser_pilot
