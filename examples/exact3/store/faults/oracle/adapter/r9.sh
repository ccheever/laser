# WORKAROUNDS R9: the integrated tests fail when K is skipped. For each public
# route of the adapter (oracle/adapter/r9.tsv: what Rust calls, the K export,
# a first line that answers wrongly), build the library with that export
# answering wrongly and run the adapter's release tests over it. Each run must
# fail. A route that let Rust answer would pass.
set -euo pipefail
here=$PWD
refused=0
while IFS=$'\t' read -r name export guard; do
    python3 - "$S/cut.lsrk" "$S/r9cut.lsrk" "$export" "$guard" <<'PY'
import sys
from pathlib import Path
src, dst, export, guard = sys.argv[1:]
text = Path(src).read_text()
assert text.count(export) == 1, export
at = text.index(export)
line = text.index('\n', text.index('\tfacets', at)) + 1
Path(dst).write_text(text[:line] + '\t' + guard + '\n' + text[line:])
PY
    "$LASER" build "$S/r9cut.lsrk" --release --target=native64 --emit-abi "$S/r9cut" --static-lib "$S/libr9cut.a" >/dev/null
    log="$S/r9-${export//[^a-z_]/}.log"
    status=0
    (KLIB=r9cut source oracle/adapter/prepare.sh r9 && timeout 2400 cargo test --offline --locked --release -p exact-store-faults -p exact-store-reader --no-fail-fast -- --test-threads=2) >"$log" 2>&1 || status=$?
    failed=$(grep -o '[0-9]* failed' "$log" | awk '{s+=$1} END {print s+0}')
    if [[ $status == 124 ]]; then failed="a timeout:"; fi
    if [[ $status == 0 || $failed == 0 ]]; then
        echo "R9: $name answered wrongly by K and every test passed ($log)"
        exit 1
    fi
    echo "R9: $name answered wrongly by K: $failed tests failed"
    refused=$((refused+1))
done < oracle/adapter/r9.tsv
echo "$refused skipped K routes refused by the integrated tests"
