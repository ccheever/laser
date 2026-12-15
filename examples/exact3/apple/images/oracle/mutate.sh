#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="${CARGO_TARGET_DIR:?}/aim"
mkdir -p "$TMPDIR"
all=no
if [ "$#" -eq 0 ]; then
  all=yes
  set -- export.lsrk wide.lsrk build.lsrk storage.lsrk scene_bridge.lsrk session.lsrk entries.lsrk entry_flow.lsrk events.lsrk admission.lsrk owner.lsrk
fi
for file in "$@"; do
  export AIM_MODE=sample
  limit=40
  if [ "$file" = build.lsrk ] || [ "$file" = export.lsrk ]; then export AIM_MODE=generation; limit=10000; fi
  if [ "$file" = wide.lsrk ]; then export AIM_MODE=wide; fi
  if [ "$file" = storage.lsrk ]; then export AIM_MODE=storage; fi
  if [ "$file" = owner.lsrk ]; then export AIM_MODE=owner; fi
  status=0
  case "$file" in
    */*|.*|types.lsrk) exit 2 ;;
    *.lsrk) test -f "$file" ;;
    *) exit 2 ;;
  esac
  rm -f "$TMPDIR/$file.tsv"
  kmutate "$file" --root . --max "$limit" --jobs "${KMUTATE_JOBS:-1}" --timeout 90 --out "$TMPDIR/$file.tsv" --run 'if [ -n "${K_SHELL_ENV:-}" ]; then . "$K_SHELL_ENV"; fi; ./check.sh "$AIM_MODE" && { [ "$AIM_MODE" != storage ] || ./check.sh sample; }' || status=$?
  if [ "$status" != 0 ]; then
    [ "$status" = 1 ] || exit "$status"
    python3 - "$file" "$TMPDIR" <<'PYTHON'
import csv,sys
from pathlib import Path
def edits(path):
    with open(path) as f:
        return {tuple(r[k] for k in ('file','line','was','became')) for r in csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE)
                if r.get('result','SURVIVED')!='refused' and r['file']==sys.argv[1]}
observed=edits(Path(sys.argv[2])/(sys.argv[1]+'.tsv'))
assert observed and observed==edits('mutation-survivors.tsv'),observed
PYTHON
  fi
done
if [ "$all" = yes ]; then python3 oracle/audit.py "$TMPDIR"; fi
