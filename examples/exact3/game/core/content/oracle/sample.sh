#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d "$CARGO_TARGET_DIR/content-sample.XXXXXXXX")
export TMPDIR="$work"
echo "$work"
mkdir "$work/group"
cp -r join *.lsrk oracle "$work/group"
# No unrelated schemas, test replacements or fixture helpers.
(cd ..; cat types.lsrk vendor/game/data/current/{primitives,sip,text,digest}.lsrk $(cat base/data.join)
 PYTHONPATH=oracle python3 -c 'from pathlib import Path; from base.wire_provider import source; print(source(Path.cwd(),False),end="")'
    PYTHONPATH=oracle python3 -c 'from shared import joined; print(joined(),end="")'
 sed -n '/^fn gc_schema_compare(/,/^$/p' schema/registry.lsrk
 sed -n '/^const GC_WORLD_HEAD:/p; /^pub fn gc_world_new(/,/^$/p' world/world.lsrk
 cat world/access.lsrk world/resources.lsrk
) > "$work/group/providers.lsrk"
GROUP="$PWD" python3 oracle/owner.py > "$work/group/providers"
cd "$work/group"
files=()
while IFS= read -r path; do files+=("$path"); done < join
files+=(native_owner.lsrk)
if (( $# )); then files=("$@"); fi
status=0
for file in "${files[@]}"; do
    driver='bash oracle/mutation-check.sh'
    if [[ $file == session.lsrk ]]; then driver='bash oracle/session-sample.sh'; fi
    if [[ $file == native_owner.lsrk ]]; then driver='bash oracle/owner-sample.sh'; fi
    kmutate "$file" --root . --run "$driver" --seed "${SAMPLE_SEED:-1}" --max "${SAMPLE_SIZE:-6}" --jobs "${SAMPLE_JOBS:-2}" --out "$work/$file.tsv" || status=$?
done
exit "$status"
