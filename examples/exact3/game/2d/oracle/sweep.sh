#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/g2.sweep.XXXXXXXX")"
echo "Tables in $TMPDIR"
status=0
while read -r name; do
    export G2_MODULE="$name.lsrk"
    case "$name" in
        hud|report|text) seed=2 ;;
        *) seed=1 ;;
    esac
    kmutate "$G2_MODULE" --root . --seed "$seed" --jobs 2 --timeout 90 --out "$TMPDIR/$name.tsv" \
        --run 'if [ -n "$BASH_ENV" ]; then . "$BASH_ENV"; fi; ./check.sh mutant' || status=1
done < modules
exit "$status"
