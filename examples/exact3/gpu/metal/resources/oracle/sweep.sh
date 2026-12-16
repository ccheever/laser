set -euo pipefail
python3 ../oracle/group.py replay
root="$TMPDIR/sweep"
mkdir -p "$root"
cp "$TMPDIR"/{cases,shared,gm_resources}.lsrk "$root/"
cd "$root"
kmutate gm_resources.lsrk --root . --run '"$LASER" test cases.lsrk --json' --out "$TMPDIR/mutations.tsv"
