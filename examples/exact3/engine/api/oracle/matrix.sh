#!/usr/bin/env bash
# Observe the group and feature assertions on the unmodified API test target.
set -euo pipefail
s="$EA_BUILD"
for cfg in default selected; do
    unset RUSTFLAGS
    if [[ $cfg == selected ]]; then
        export RUSTFLAGS='--cfg exact_native --cfg exact_typography --cfg exact_canvas_draw'
    fi
    (cd "$RUST_TREE" && cargo test --offline --locked -p exact-engine-api --test completions -- \
        completion_matrix drawing_reply_selection_matches_the_build_configuration --exact --show-output) > "$s/$cfg.matrix" 2>&1 || {
        tail -30 "$s/$cfg.matrix"
        exit 1
    }
done
