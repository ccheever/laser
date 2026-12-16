#!/bin/bash
set -euo pipefail
tmp=$(mktemp -d "$CARGO_TARGET_DIR/fault.XXXXXXXX")
cd oracle
if [[ $1 == errors ]]; then
    python3 messages.py > "$tmp/vectors.lsrk"
else
    group=$1
    if [[ $group == migration || $group == migration_types ]]; then group=report; fi
    python3 replay.py "$group" > "$tmp/vectors.lsrk"
fi
cd ..
if [[ $1 == columns && -z ${SAVES_PILOT:-} ]]; then
    # Match the standalone import stage, using the mutated group file.
    cp "$SAVES_CORE"/shared/{page_layout,columnkind,kind,versions,detached,slot}.lsrk "$tmp/"
    cat oracle/columns_imports.lsrk columns.lsrk > "$tmp/src.lsrk"
elif [[ $1 == head ]]; then
    cp head.lsrk "$tmp/src.lsrk"
elif [[ $1 == errors ]]; then
    (cd "$SAVES_CORE"; xargs cat < base/join; xargs cat < base/data.join; cat history/vendor/game/data/wire.lsrk) > "$tmp/src.lsrk"
    cat errors.lsrk >> "$tmp/src.lsrk"
elif [[ $1 == plan ]]; then
    cp plan.lsrk "$tmp/src.lsrk"
elif [[ $1 == write || $1 == digest ]]; then
    (cd "$SAVES_CORE"; xargs cat < base/join; xargs cat < base/data.join) > "$tmp/src.lsrk"
    cat "$1.lsrk" >> "$tmp/src.lsrk"
elif [[ $1 == routes || $1 == adopt ]]; then
    cat "$SAVES_CORE/vendor/game/data/text.lsrk" routes.lsrk plan.lsrk adopt.lsrk > "$tmp/src.lsrk"
else
    python3 oracle/join.py "$tmp/src.lsrk"
fi
cat "$tmp/src.lsrk" "$tmp/vectors.lsrk" > "$tmp/trial.lsrk"
case "$1" in
    stream|claims|register|prepared|transfer|authored) python3 oracle/reduced.py "$tmp/trial.lsrk" ;;
esac
if [[ -n ${SAVES_PILOT:-} ]]; then
    "$SAVES_PILOT" "$tmp/trial.lsrk"
else
    "$LASER" test "$tmp/trial.lsrk"
fi
