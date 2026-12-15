#!/bin/bash
# Replay the same public observations against the replacement library.
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
export GC_ABI="$out/combined/joined.rs" CARGO_TARGET_DIR="$out/integrated-target"
export RUSTFLAGS="-Lnative=$out" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PKG_NAME=exact-game-core
mkdir -p "$out/access/resources"
cd "$out/integrated/game"
cargo build --offline --locked -p exact-game-core --message-format=json > "$out/access/build.jsonl"
mapfile -t libs < <(python3 - "$out/access/build.jsonl" <<'PY'
import json, sys
from pathlib import Path
dirs = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(dirs):
    print('-Ldependency=' + str(path))
PY
)
for probe in resources lookup difference; do
    source="$out/resources.rs"
    if [[ $probe == lookup ]]; then source="$out/capabilities/lookup.rs"; fi
    if [[ $probe == difference ]]; then source="$out/difference/difference.rs"; fi
    rustc --edition 2021 --test --crate-name "$probe" \
        --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
        "${libs[@]}" -Lnative="$out" "$source" -o "$out/access/$probe-test"
    (cd "$out/access" && "./$probe-test" --test-threads=1 > "$probe.log" 2>&1) || {
        tail -25 "$out/access/$probe.log"
        exit 1
    }
    grep '^test result:' "$out/access/$probe.log"
done
cd "$out/access"
python3 "$here/vectors.py"
cmp resources.bin ../resources.bin
cmp capabilities.txt ../capabilities/capabilities.txt
cmp capability_reasons.txt ../capabilities/capability_reasons.txt
cmp differences.txt ../difference/differences.txt
