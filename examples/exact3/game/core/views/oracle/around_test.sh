# kmutate copies only the group. PRELUDE holds the immutable dependencies.
set -eu
d=$(mktemp -d "$CARGO_TARGET_DIR/around.XXXXXXXX")
trap 'rm -rf "$d"' EXIT
grep '^around ' oracle/vectors > "$d/vectors"
{
    cat "$PRELUDE" around.lsrk
    sed -n '/^fn gc_views_replay_around(/,/^$/p; /^pub fn test_gc_views_around_/,/^$/p' oracle/replay.lsrk
    python3 oracle/replay.py "$d/vectors"
} > "$d/replay.lsrk"
"$LASER" test "$d/replay.lsrk"
