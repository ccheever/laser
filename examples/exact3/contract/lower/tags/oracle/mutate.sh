#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
cd "$(dirname "$0")/../.."
out=$(mktemp -d "$CARGO_TARGET_DIR/lower-tag-mutations.XXXXXXXX")
export TMPDIR="$out"
echo "$out"
if [ "$#" -eq 0 ]; then set -- lookup spelling valued roles tables validation tree link; fi
for part in "$@"; do
    echo "$part"
    command='./tags/check.sh mutant'
    case "$part" in
        roles|tables) command="python3 -B tags/oracle/portable_mutant.py $part" ;;
        validation|tree|link) command='python3 -B tags/oracle/portable_mutant.py' ;;
    esac
    kmutate "tags/$part.lsrk" --root . --out "$out/$part.tsv" --jobs 1 \
        --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '"$command" \
        >"$out/$part.log" 2>&1 || { tail -8 "$out/$part.log" | cut -c1-200; test -e "$out/$part.tsv" || exit 1; }
    tail -3 "$out/$part.log" | cut -c1-200
done
