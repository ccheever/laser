#!/usr/bin/env bash
set -eu
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cat $(cat modules) tests/*.lsrk oracle/replay.lsrk "$W/${1:-vectors}.lsrk" > "$W/replay.lsrk"
"$LASER" test "$W/replay.lsrk" --target=native64
