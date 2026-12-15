#!/usr/bin/env bash
set -eu
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
while read -r name; do cat "$name.lsrk"; echo; done < order > mutant.lsrk
cat oracle/{state,observe_vectors,session_vectors,private,limits,cache_limits,callbacks,ownership}.lsrk >> mutant.lsrk
python3 oracle/wasm.py mutant.lsrk
