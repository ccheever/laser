#!/usr/bin/env bash
set -eo pipefail
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")/../.."
export TMPDIR="$CARGO_TARGET_DIR/ledger-repro"
mkdir -p "$TMPDIR"
cp shared.lsrk shared/{session,captures}.lsrk "$TMPDIR/"
cp "ledger/repro/${1:?module}.lsrk" "$TMPDIR/probe.lsrk"
cd "$TMPDIR"
if [[ $1 == representatives ]]; then
    exec "$LASER" build probe.lsrk --release --lean --target=wasm32 -o probe.wasm
fi
exec "$LASER" test probe.lsrk --native-timeout-ms 3600000 --json
