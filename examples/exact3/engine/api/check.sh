#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source oracle/env.sh
python3 oracle/snapshot.py
if [[ ${1:-} == faults ]]; then
    shift
    exec bash oracle/faults.sh "$@"
fi
if [[ ${1:-} == k ]]; then
    bash oracle/build.sh
    bash oracle/shared.sh
    bash oracle/check-matrix.sh k
    python3 oracle/inputs.py
    exit
fi
: "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}"
if [[ ${1:-} == bench ]]; then
    if [[ ! -x "$s/compare" || oracle/main.rs -nt "$s/compare" || ! -f "$s/evidence.json" ]]; then bash check.sh; fi
    "$s/compare" bench
    exit
fi
rm -f "$s/evidence.json"
python3 oracle/versions.py
bash oracle/ignored.sh stock
bash oracle/matrix.sh
bash oracle/harvest.sh
bash oracle/ignored.sh harvest
bash oracle/vectors.sh
python3 oracle/pack.py
python3 oracle/pack.py --small
bash oracle/check.sh | tee "$s/check.log"
bash oracle/shared.sh | tee "$s/shared.log"
bash oracle/generated.sh | tee "$s/generated.log"
bash oracle/check-matrix.sh | tee "$s/matrix.log"
python3 oracle/mutate.py > "$s/mutations.log"
bash oracle/adapter/run.sh
bash oracle/ignored.sh adapter
python3 oracle/inputs.py
python3 oracle/evidence.py
