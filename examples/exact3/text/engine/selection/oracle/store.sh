#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cat support.txt store.lsrk owner.lsrk > native.lsrk
"$LASER" build native.lsrk --owner TeSelectionOwner --lean --release --emit-abi api --static-lib libte_selection.a --json > proof.json
rustc --edition=2021 --crate-type=rlib --crate-name te_selection -O -L native=. -l static=te_selection api/native.rs -o libte_selection.rlib
rustc --edition=2021 --extern te_selection=libte_selection.rlib -L native=. store.rs -o verify
# A mutated lower bound can loop forever. Bound CPU in the test child only.
(ulimit -t 4; exec ./verify)
