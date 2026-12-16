#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
if (( ${SAMPLE_SIZE:-6} > 40 || ${SAMPLE_JOBS:-2} > 2 )); then
    echo "Use at most 40 faults and two workers" >&2
    exit 2
fi
work=$(mktemp -d "$CARGO_TARGET_DIR/content-sample.XXXXXXXX")
export TMPDIR="$work"
echo "$work"
mkdir "$work/group"
cp -r join *.lsrk oracle "$work/group"
# No unrelated schemas, test replacements or fixture helpers.
(cd ..; cat types.lsrk vendor/game/data/current/{primitives,sip,text,digest}.lsrk $(cat base/data.join)
 PYTHONPATH=oracle python3 -c 'from pathlib import Path; from base.wire_provider import source; print(source(Path.cwd(),False),end="")'
    PYTHONPATH=oracle python3 -c 'from shared import directory,internal; print("".join(internal(directory/f) for f in ("arguments.lsrk","payload.lsrk","registration.lsrk","calls.lsrk","argwire.lsrk","records.lsrk","diagnostics.lsrk")), end="")'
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
    python3 - "$file" "$work/$file.inputs" <<'PY'
from pathlib import Path
import hashlib, os, sys
files = [Path('join'), *map(Path, Path('join').read_text().splitlines()),
         Path('native_owner.lsrk'), Path('providers'), Path('providers.lsrk')]
files += [p for p in Path('oracle').rglob('*') if p.is_file() and p.suffix not in ('.tsv', '.pyc')]
h = hashlib.sha256()
for path in sorted(files):
    h.update(str(path).encode() + b'\0' + hashlib.sha256(path.read_bytes()).digest())
pin = os.environ.get('K_PIN') or os.environ['LASER_PIN']
Path(sys.argv[2]).write_text(f'{sys.argv[1]}\t{pin}\t{h.hexdigest()}\n')
PY
    fast=()
    case "$file" in
        seeds.lsrk|command_value.lsrk|display.lsrk)
            fast=(--fast "python3 oracle/fast.py $file") ;;
    esac
    kmutate "$file" --root . "${fast[@]+"${fast[@]}"}" --run "$driver" --seed "${SAMPLE_SEED:-1}" --max "${SAMPLE_SIZE:-6}" --jobs "${SAMPLE_JOBS:-2}" --out "$work/$file.tsv" || status=$?
done
exit "$status"
