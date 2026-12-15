#!/bin/bash
set -euo pipefail
export PRELUDE="$TMPDIR/prelude.lsrk"
mkdir -p "$TMPDIR/mutation"
cp -r oracle "$TMPDIR/mutation"
for file in "$@"; do
    cat ../types.lsrk > "$PRELUDE"
    if [[ $file == audit.lsrk ]]; then cat ../world/vendor/game/store/{types,base/column_stats}.lsrk >> "$PRELUDE"; fi
    cp "$file" "$TMPDIR/mutation/"
    echo "$file" > "$TMPDIR/mutation/join"
    sed -n "/^fn gc_views_replay_${file%.lsrk}(/,/^$/p" oracle/replay.lsrk > "$TMPDIR/mutation/oracle/replay.lsrk"
    if [[ $file == around.lsrk ]]; then sed -n '/^pub fn test_gc_views_around_bad_cursor/,/^$/p' oracle/replay.lsrk >> "$TMPDIR/mutation/oracle/replay.lsrk"; fi
    grep "^${file%.lsrk} " oracle/vectors > "$TMPDIR/mutation/oracle/vectors"
    kmutate "$TMPDIR/mutation/$file" --root "$TMPDIR/mutation" --run 'bash -c "source $LANE_ROOT/lane-env.sh && source oracle/test.sh"' --out "$TMPDIR/$file.tsv" --timeout 40 --jobs 2 || test $? = 1
done
