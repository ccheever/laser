#!/usr/bin/env bash
set -eo pipefail
export TMPDIR="$CARGO_TARGET_DIR/hosted"
mkdir -p "$TMPDIR"
source oracle/sdk.sh
if [[ -n ${HOSTED_SDK:-} ]]; then export SDKROOT="$HOSTED_SDK"; fi
if [[ "$1" == --file ]]; then exec "$LASER" test "$2"; fi
exec python3 -B oracle/fast.py "$@"
