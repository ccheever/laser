#!/bin/bash
# Keep each profile's dependency paths stable until its plan tests finish.
set -euo pipefail
bash "$src/oracle/faces.sh"
for kind in reference-boot reference selected-stock dynamic-boot dynamic selected; do
    status=0
    case "$kind" in
        selected*) run=selected ;;
        *) run=dependent ;;
    esac
    bash "$src/oracle/$run.sh" "$kind" >"$d/$kind.log" 2>&1 || status=$?
    echo "$status" >"$d/$kind.status"
    echo "$kind product selection exited $status"
    grep -E '^test result:|^test .*FAILED|^error' "$d/$kind.log" || true
done
