#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
if [[ -n ${KMUTATE_ROOT:-} ]]; then
  cat "$SC_BASE" $(cat sources.txt) "$SC_REPLAY" >trial.lsrk
  # The same K tests as the three-arm run. Keep every checked operation.
  "$LASER" build trial.lsrk --dev --lean --force-all-checks --emit-abi abi --static-lib libtrial.a >build.log
  cc -ffp-contract=off main.c libtrial.a -lm -o trial
  python3 -c 'import subprocess,sys; sys.exit(subprocess.run(["./trial"],timeout=15).returncode)'
  exit
fi
cd "$(dirname "$0")/.."
run=$(mktemp -d "$CARGO_TARGET_DIR/faults.XXXXXXXX")
echo "$run"
export SC_BASE="$run/prelude" SC_REPLAY="$run/replay"
export TMPDIR="$run"
python3 -B - <<'PY'
from pathlib import Path
import sys,os
sys.path.insert(0,'oracle')
from join import join
from replay import tests
import re
Path(os.environ['SC_BASE']).write_text(join().split(Path("common.lsrk").read_text())[0])
Path(os.environ['SC_REPLAY']).write_text(''.join(tests()).replace('pub fn test_cs_','@export_abi\npub fn test_cs_'))
PY
mkdir -p "$run/src/oracle"
cp *.lsrk sources.txt "$run/src/"
cp oracle/mutate.sh "$run/src/oracle/"
cd "$run/src"
{
  echo '#include "abi/trial.h"'
  echo 'int main(void) { bool answer = false;'
  sed -n 's/^pub fn \(test_cs_[A-Za-z0-9_]*\)() -> bool:.*/if (laser_\1(\&answer) || !answer) return 1;/p' "$SC_REPLAY"
  echo 'return 0; }'
} >main.c
grep -q 'if (laser_test_' main.c
if [[ $# -eq 0 ]]; then set -- $(cat sources.txt); fi
status=0
for file in "$@"; do
  kmutate "$file" --root . --run 'bash oracle/mutate.sh' --max "${SC_SAMPLE:-2}" --jobs "${SC_JOBS:-2}" --out "$run/$file.tsv" || status=1
done
exit "$status"
