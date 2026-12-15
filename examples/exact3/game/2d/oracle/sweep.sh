#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/g2.sweep.XXXXXXXX")"
echo "Tables in $TMPDIR"
./check.sh pack >"$TMPDIR/prepare.log" || { cat "$TMPDIR/prepare.log"; exit 1; }
cases=$(head -1 "$TMPDIR/prepare.log" | cut -c9-)
status=0
if [ "$#" -eq 0 ]; then set -- $(cat modules); fi
for name in "$@"; do
    case "$name" in
        atlas|examples|text) seed=3 ;;
        hud|report) seed=2 ;;
        *) seed=1 ;;
    esac
    (cd "$cases/$name" && kmutate "$name.lsrk" --root . --seed "$seed" --jobs 2 --timeout 180 --out "$TMPDIR/$name.tsv" \
        --run 'if [ -n "$BASH_ENV" ]; then . "$BASH_ENV"; fi; python3 trial.py') || status=1
    test -s "$TMPDIR/$name.tsv" || exit 2
done
exit "$status"
