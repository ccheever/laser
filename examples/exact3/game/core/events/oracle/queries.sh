#!/bin/bash
set -euo pipefail
out=$TMPDIR
deps=$1/debug
cd "$RUST_TREE/game"
mapfile -t libs < <(find "$deps" -name 'lib*.rlib' -o -name 'lib*.so' | sed 's@/[^/]*$@@' |sort -u |sed 's/^/-Ldependency=/')
mapfile -t core < <(find "$deps" -name 'libexact_game_core*.rlib')
test "${#core[@]}" == 1
rustc --edition 2021 --test --extern exact_game_core="${core[0]}" "${libs[@]}" "$E/oracle/queries.rs" -o "$out/queries"
EVENTS_LOG="$out/queries.bin" "$out/queries" --nocapture --test-threads=1 >"$out/queries.log"
