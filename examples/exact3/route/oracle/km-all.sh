set -euo pipefail
source "$(dirname "$0")/env.sh"
mkdir -p "$S/km"
complete=no
if [[ $# == 0 ]]; then
    complete=yes
    set -- api chain codec geometry index location project router runner table values vendor/location/store vendor/location/url vendor/base/text
fi
for file in "$@"; do
    name=$(basename "$file")
    echo "Testing $file"
    rm -f "$S/km/$name.tsv"
    kmutate "$file.lsrk" --root . --run 'bash oracle/km.sh' --jobs "${KM_JOBS:-2}" --timeout 45 --out "$S/km/$name.tsv" > "$S/km/$name.log" 2>&1 || {
        tail -10 "$S/km/$name.log"
        test -s "$S/km/$name.tsv" || exit 1
    }
    grep -E '^kmutate: .*40 seeded, [0-9]+ refused, 0 timed out,' "$S/km/$name.log"
    test "$(wc -l < "$S/km/$name.tsv")" -eq 41
done
if [[ "$complete" = yes ]]; then
    python3 oracle/km-report.py
fi
