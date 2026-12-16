#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
group=foundation
driver=oracle/mutation.py
inputs=(foundation types.lsrk vendor/base oracle)
if [[ ${1:-} == --styles ]]; then
    shift
    group=styles
    driver=styles/oracle/portable_mutant.py
    inputs+=(styles tags locales values shared/occurrences.lsrk vendor)
fi
if [[ $# == 0 ]]; then
    echo "Supply only changed $group file stems, without .lsrk" >&2
    exit 2
fi
for part in "$@"; do
    if [[ ! $part =~ ^[a-z0-9_]+$ || ! -f $group/$part.lsrk ]]; then
        echo "Unknown $group file stem: $part" >&2
        exit 2
    fi
done
out=$(mktemp -d "$CARGO_TARGET_DIR/lower-$group-mutations.XXXXXXXX")
export TMPDIR="$out"
echo "$out"
# Include the generator, its vectors and all potential K dependencies.
find "${inputs[@]}" -type f \( -name '*.lsrk' -o -name '*.py' -o -name '*.js' -o -name '*.sh' \
    -o -name '*.tsv' -o -name '*.txt' \) -print0 | sort -zu | xargs -0 sha256sum >"$out/inputs.sha256"
sha256sum "$LASER" "$LASER_LEAN_CHECK" >>"$out/inputs.sha256"
printf '%s\n' "$K_PIN" >"$out/compiler-pin"
status=0
for part in "$@"; do
    echo "$part"
    run='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; python3 -B '"$driver $part"
    kmutate "$group/$part.lsrk" --root . --out "$out/$part.tsv" --jobs 1 --max 40 \
        --fast "$run --fast" --run "$run --fast && python3 -B $driver $part" >"$out/$part.log" 2>&1 || status=$?
    tail -8 "$out/$part.log" | cut -c1-200
    test -s "$out/$part.tsv"
done
sha256sum --quiet -c "$out/inputs.sha256"
exit "$status"
