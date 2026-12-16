#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${KMUTATE_ROOT:-} ]]; then
  cat "$SU_PREFIX" >trial.lsrk
  while read -r file; do cat "$file" >>trial.lsrk; done <sources.txt
  cat oracle/replay.lsrk oracle/limits.lsrk >>trial.lsrk
  "$LASER" build trial.lsrk --dev --lean --force-all-checks --emit-abi abi --static-lib libtrial.a > build.log
  cc -ffp-contract=off -I. oracle/trial.c libtrial.a -lm -o trial
  ./trial <oracle/names.txt
  python3 -c 'import subprocess,sys; sys.exit(subprocess.run(["./trial","tree"],stdin=open("oracle/vectors.txt"),timeout=60).returncode)'
  exit
fi
group=$PWD
mkdir -p "$CARGO_TARGET_DIR/substitute"
export TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/substitute/mutation.XXXXXXXX")
export SU_PREFIX="$TMPDIR/base.lsrk"
source oracle/join.sh >"$SU_PREFIX"
echo "$TMPDIR"
status=0
for file in "$@"; do
  kmutate "$file" --root . --jobs 1 --max "${SU_MAX:-1}" --seed "${SU_SEED:-1}" --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; bash oracle/mutate.sh' --out "$TMPDIR/$file.tsv" || status=1
done
exit "$status"
