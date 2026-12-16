#!/bin/bash
# Run from any directory. Inputs are relative to game/core, as in coverage.csv.
set -euo pipefail
out=$1
shift
mkdir -p "$out"
out=$(cd "$out" && pwd -P)
export TMPDIR="$out" PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")/../.."
here=$PWD/delivery/oracle
export GC_DELIVERY_SHARED="$PWD/shared"
full=$#
if [[ $# == 0 ]]; then
    set -- delivery/{kinds,state,counts,pending,registered,payload,drain,values,policy,loan,cursor}.lsrk base/{chance,world_chance,lz,lz_decode,sections,roll_at}.lsrk
fi
# Copy only the actual inputs. A full core checkout includes unrelated
# group fixtures and their size grows with each integration merge.
root=$(mktemp -d "$out/inputs.XXXXXXXX")
trap 'rm -rf "$root"' EXIT
for src in base/join $(cat base/join) delivery/join $(sed 's:^:delivery/:' delivery/join) \
           base/{chance_tests,section_tests,roll_at}.lsrk oracle/base/{blocks.lsrk,samples.txt} \
           delivery/registered.lsrk delivery/payload.lsrk delivery/pending.lsrk delivery/oracle/{registered.py,registered_cases.lsrk,payload_cases.lsrk,pending_cases.lsrk,pending_replay.lsrk,fault.sh,fault.mjs,base_replay.py,base_cases.lsrk,edges.lsrk,garden.lsrk,garden.py,private.lsrk,replay.lsrk,vectors.lsrk}; do
    mkdir -p "$root/$(dirname "$src")"
    cp "$src" "$root/$src"
done
cd "$root"
for path in "$@"; do
    case "$path" in
        base/roll_at.lsrk) kind=garden ;;
        base/*|delivery/loan.lsrk) kind=base ;;
        delivery/registered.lsrk) kind=registered ;;
        delivery/payload.lsrk) kind=payload ;;
        delivery/pending.lsrk) kind=pending ;;
        delivery/*) kind=delivery ;;
        *) exit 2 ;;
    esac
    name=$(basename "$path" .lsrk)
    echo "Running $path"
    kmutate "$path" --root . --max 40 --fast "bash delivery/oracle/fault.sh $kind" \
      --run "FAULT_NATIVE=1 bash delivery/oracle/fault.sh $kind" \
      --timeout 120 --jobs "${MUTATION_JOBS:-2}" --out "$out/$name.tsv" > "$out/$name.log" 2>&1 || {
        if ! grep -q ' seeded, ' "$out/$name.log" || ! test -s "$out/$name.tsv"; then
            tail -10 "$out/$name.log"
            exit 1
        fi
    }
    grep ' seeded, ' "$out/$name.log"
    grep -q ', 0 timed out,' "$out/$name.log" || exit 1
done
if [[ $full == 0 ]]; then
    python3 "$here/audit.py" "$out" > "$out/sweep.json"
    cat "$out/sweep.json"
fi
