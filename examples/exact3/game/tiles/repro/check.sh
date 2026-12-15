#!/bin/bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
set -euo pipefail
cd "$(dirname "$0")"
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
IFS=. read -r major minor patch < <(bun --version)
echo "Bun $major.$minor.$patch meets 1.4.5 floor (1=yes, 0=no)"
"$LASER" run registration.lsrk --entry gt_registration -- "$major" "$minor" "$patch"
cd "$RUST_TREE/game"
exec cargo test --offline --locked -p exact-game-tiles --test suite every_test_file_is_registered -- --exact
