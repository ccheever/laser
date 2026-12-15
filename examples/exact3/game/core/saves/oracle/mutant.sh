#!/bin/bash
set -euo pipefail
tmp=$(mktemp -d "$CARGO_TARGET_DIR/fault.XXXXXXXX")
cd oracle
python3 replay.py "$1" > "$tmp/vectors.lsrk"
cd ..
if [[ $1 == head ]]; then
    cp head.lsrk "$tmp/src.lsrk"
elif [[ $1 == routes || $1 == adopt ]]; then
    cat "$SAVES_CORE/vendor/game/data/text.lsrk" routes.lsrk adopt.lsrk > "$tmp/src.lsrk"
else
    python3 oracle/join.py "$tmp/src.lsrk"
fi
cat "$tmp/src.lsrk" "$tmp/vectors.lsrk" > "$tmp/trial.lsrk"
"$LASER" test "$tmp/trial.lsrk"
