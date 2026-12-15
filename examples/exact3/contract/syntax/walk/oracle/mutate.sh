#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${KMUTATE_ROOT:-} ]]; then
  cat "$WALK_BASE" binds.lsrk walk.lsrk tests.lsrk oracle/replay.lsrk "$WALK_REPLAY" > mutated.lsrk
  source oracle/fast.sh mutated.lsrk
  exit
fi
export WALK_BASE="$PWD/../shared.lsrk"
run=$(mktemp -d "$CARGO_TARGET_DIR/walk/fault.XXXXXXXX")
export WALK_REPLAY="$run/vectors.lsrk"
cp oracle/vectors.txt "$run"
(cd "$run"; python3 -B "$OLDPWD/oracle/replay.py") >"$WALK_REPLAY"
echo "$run"
result=0
for file in "${@}"; do
  kmutate "$file" --root . --max "${WALK_MUTATE_MAX:-2000}" --jobs "${WALK_MUTATE_JOBS:-2}" --run 'bash oracle/mutate.sh' --out "$run/$file.tsv" || { echo "See $run/$file.tsv"; result=1; }
done
exit "$result"
