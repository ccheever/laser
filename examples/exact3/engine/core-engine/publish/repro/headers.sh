#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
folder="$CARGO_TARGET_DIR/ce-publish/repro"
mkdir -p "$folder"
{ sed 's/^pub //' ../shared/covered_slots.lsrk; echo; cat repro/arena_header.lsrk; } > "$folder/arena_header.lsrk"
"$LASER" check "$folder/arena_header.lsrk"
