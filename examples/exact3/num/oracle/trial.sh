#!/usr/bin/env bash
# kmutate runs this in the private copy corresponding to a single fault.
set -euo pipefail
export d="$(mktemp -d "${TMPDIR:-$CARGO_TARGET_DIR}/num-trial.XXXXXXXX")"
trap 'rm -rf "$d"' EXIT
bash oracle/join.sh
cat "$d/direct.lsrk" oracle/vectors.lsrk > "$d/trial.lsrk"
"$LASER" test "$d/trial.lsrk" --target=native64
