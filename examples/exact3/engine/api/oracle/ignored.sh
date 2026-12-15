#!/usr/bin/env bash
set -euo pipefail
s="$EA_BUILD"
phase=$1
if [[ $phase != stock ]]; then cd "$s/workspace"; fi
if [[ $phase == stock ]]; then
    cd "$RUST_TREE"
elif [[ $phase == harvest ]]; then
    export EA_LOG="$s/ignored.calls"
    : > "$EA_LOG"
fi
export RUSTFLAGS='--cfg exact_native --cfg exact_typography --cfg exact_canvas_draw'
result=0
cargo test --offline --locked -p exact-engine-api --test completions -- --ignored > "$s/ignored.$phase" 2>&1 || result=$?
# Preserve the result of this separate, non-gating upstream probe.
grep -E '(^test native::|^test result:|^\[\()' "$s/ignored.$phase"
if [[ $result != 0 ]]; then
    grep -q '^test result: FAILED.' "$s/ignored.$phase" || exit "$result"
fi
if [[ $phase != stock ]]; then
    diff -u <(grep -E '(^test native::|^\[\()' "$s/ignored.stock" | sort) \
            <(grep -E '(^test native::|^\[\()' "$s/ignored.$phase" | sort)
fi
