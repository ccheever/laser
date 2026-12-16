#!/bin/bash
set -euo pipefail
export W=$(mktemp -d "$TMPDIR/run.XXXXXX")
case "$GP_FILE" in
    owner.lsrk|types.lsrk) bash oracle/store.sh ;;
    stage.lsrk) bash oracle/stage.sh ;;
    *) cat vendor/base/libm/*.lsrk $(cat modules) oracle/private.lsrk >"$W/tests.lsrk"
       python3 oracle/replay.py >>"$W/tests.lsrk"
       "$LASER" test "$W/tests.lsrk" --json ;;
esac
