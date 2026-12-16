#!/usr/bin/env bash
set -euo pipefail
out="$(mktemp -d "$TMPDIR/audit.XXXXXXXX")"
echo "$out"
export CORE_VECTORS="$out/lead" STORE_VECTORS="$out/storage"
mkdir "$CORE_VECTORS" "$STORE_VECTORS"
(cd "$CORE_VECTORS" && bash "$CORE/oracle/harvest.sh" && python3 "$CORE/oracle/vectors.py" > vectors.lsrk)
bash storage/check.sh vectors
# Exclude replays, the Rust adapter and the unmodified base snapshot.
if (( $# == 0 )); then
    set -- types.lsrk lead/{action,action_bits,column,slot,table_work,window2d,window_storage}.lsrk storage/*.lsrk
fi
status=0
for file in "$@"; do
    test -f "$file"
    cmd="python3 oracle/audit.py $file"
    if [[ -n ${BASH_ENV:-} ]]; then cmd='. "$BASH_ENV" && '"$cmd"; fi
    # 40 faults and two jobs at most; the file's K replay is its cheapest stage.
    kmutate "$file" --root . --fast "$cmd" --run "$cmd" --max 40 --jobs 2 --timeout 120 --out "$out/$(basename "$file" .lsrk).tsv" || status=1
done
exit "$status"
