# One explicit provider per invocation. The cheap arm reads only fixed
# vectors from the staged test file. It never builds the Rust oracle.
set -euo pipefail
name=${1#sweep-}
root="$TMPDIR/sweep-$name"
mkdir -p "$root"
case "$name" in
    resources)
        TMPDIR="$root" python3 ../oracle/group.py replay
        module=gm_resources
        suite=cases
        ;;
    plan)
        python3 -c 'import sys; from oracle.plan import stage; from pathlib import Path; stage(Path(sys.argv[1]))' "$root"
        module=gm_resource_plan
        suite=plan
        ;;
    registry|tables|flight|effects)
        python3 -c 'import sys; from oracle.seams import stage; from pathlib import Path; stage(Path(sys.argv[1]),sys.argv[2])' "$root" "$name"
        module="gm_resource_$name"
        suite=$name
        ;;
    *) echo 'Specify one provider with sweep-<name>' >&2; exit 2 ;;
esac
cp oracle/wasm.mjs "$root/"
cd "$root"
tests=$(grep -c '^pub fn test_gm_resources_' "$suite.lsrk")
fast='"$LASER" build '"$suite"'.lsrk --release --target=wasm32 --lean -o replay.wasm && node wasm.mjs replay.wasm '"$tests"
kmutate "$module.lsrk" --root . --fast "$fast" --run '"$LASER" test '"$suite"'.lsrk --json' \
    --max 40 --jobs 2 --out "$TMPDIR/$name-mutations.tsv"
