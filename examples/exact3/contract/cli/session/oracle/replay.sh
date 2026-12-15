#!/usr/bin/env bash
set -eu
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cat observe.lsrk oracle/observe_vectors.lsrk oracle/private.lsrk > mutant.lsrk
"$LASER" test mutant.lsrk
