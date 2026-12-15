#!/bin/bash
set -euo pipefail
for kind in reference-boot reference dynamic-boot dynamic; do
    status=0
    bash "$src/oracle/dependent.sh" "$kind" >"$d/$kind.log" 2>&1 || status=$?
    echo "$status" >"$d/$kind.status"
    echo "$kind product selection exited $status"
    grep -E '^test result:|^test .*FAILED|^error' "$d/$kind.log" || true
done
for kind in selected-stock selected; do
    status=0
    bash "$src/oracle/selected.sh" "$kind" >"$d/$kind.log" 2>&1 || status=$?
    echo "$status" >"$d/$kind.status"
    echo "$kind plan-specific Tier-2 session exited $status"
    grep -E '^test result:|^test .*FAILED|^error' "$d/$kind.log" || true
done
