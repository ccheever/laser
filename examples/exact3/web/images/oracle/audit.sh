#!/usr/bin/env bash
set -eu
export WEB_LASER="$LASER" WEB_LEAN="$LASER_LEAN_CHECK"
export WEB_MUTATE="$PWD/oracle/mutant.py"
mkdir -p "$TMPDIR/mutations"
audit_root=$(mktemp -d "$TMPDIR/audit.XXXXXXXX")
if [ "$#" -eq 0 ]; then
    set -- resource stream bytes img_dims paths media index assets flow walk cache
fi
cp order oracle/state.lsrk "$audit_root/"
cp ./*.lsrk plan/resource.lsrk plan/stream.lsrk "$audit_root/"
for file in "$@"; do
    export WEB_MUTATION="$file"
    kmutate "$audit_root/$file.lsrk" --root "$audit_root" --seed 41 --out "$TMPDIR/mutations/$file.tsv" --jobs 1 --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; export LASER="$WEB_LASER" LASER_LEAN_CHECK="$WEB_LEAN"; python3 -B "$WEB_MUTATE"' >"$TMPDIR/$file.log" 2>&1 || {
        cat "$TMPDIR/$file.log"
        grep -q ' seeded, .* refused, 0 timed out,' "$TMPDIR/$file.log" || exit 1
    }
done
