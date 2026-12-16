set -euo pipefail
python3 ../oracle/group.py replay
root="$TMPDIR/sweep"
mkdir -p "$root"
cp "$TMPDIR"/{cases,shared,gm_resources}.lsrk "$root/"
python3 -c 'from oracle.plan import stage; from pathlib import Path; import os; stage(Path(os.environ["TMPDIR"])/"sweep-plan")'
first=0
second=0
(cd "$root" && kmutate gm_resources.lsrk --root . --run '"$LASER" test cases.lsrk --json' --out "$TMPDIR/mutations.tsv") || first=$?
(cd "$TMPDIR/sweep-plan" && kmutate gm_resource_plan.lsrk --root . --run '"$LASER" test plan.lsrk --json' --out "$TMPDIR/plan-mutations.tsv") || second=$?
# Keep the raw nonzero status even for documented equivalent changes.
if [[ $first != 0 ]]; then exit "$first"; fi
exit "$second"
