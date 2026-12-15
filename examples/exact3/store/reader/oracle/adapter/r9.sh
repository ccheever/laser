# WORKAROUNDS R9: the integrated tests fail when K is skipped. For each public
# function the adapter routes to K (oracle/adapter/r9.tsv: function, K export,
# a first line that answers wrongly), build the library with that export
# answering wrongly and run the dependents over it (run.sh, then host.sh if
# those pass). Each must fail. A route that let Rust answer would pass.
set -euo pipefail
here=$PWD
lib=r9
refused=0
while IFS=$'\t' read -r name export guard; do
    python3 - "$S/full.lsrk" "$S/$lib.lsrk" "$export" "$guard" <<'PY'
import sys
from pathlib import Path
src, dst, export, guard = sys.argv[1:]
text = Path(src).read_text()
at = text.index(export)
facets = text.index('\tfacets', at)
line = text.index('\n', facets) + 1
assert text.count(export) == 1
Path(dst).write_text(text[:line] + '\t' + guard + '\n' + text[line:])
PY
    "$LASER" build "$S/$lib.lsrk" --release --target=native64 --emit-abi "$S/$lib" --static-lib "$S/lib$lib.a" >/dev/null
    log="$S/r9-$name.log"
    status=0
    timeout 2400 bash oracle/adapter/run.sh "$lib" >"$log" 2>&1 || status=$?
    if [[ $status == 0 ]]; then
        timeout 2400 bash oracle/adapter/host.sh "$lib" >>"$log" 2>&1 || status=$?
    fi
    failed=$(grep -o '[0-9]* failed' "$log" | awk '{s+=$1} END {print s+0}')
    if [[ $status == 124 ]]; then failed="a timeout:"; fi
    if [[ $status == 0 || $failed == 0 ]]; then
        echo "R9: $name answered wrongly by K and every test passed ($log)"
        exit 1
    fi
    echo "R9: $name answered wrongly by K: $failed tests failed"
    refused=$((refused+1))
done < oracle/adapter/r9.tsv
echo "$refused skipped K functions refused by the integrated tests"
