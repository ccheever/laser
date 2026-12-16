set -euo pipefail
source "$(dirname "$0")/env.sh"
mkdir -p "$S/km"
if [[ $# == 0 ]]; then
    set -- runner codec table shared/route_table
fi
for file in "$@"; do
    name=$(basename "$file")
    group=route
    if [[ "$file" == shared/* ]]; then group=shared; fi
    echo "Testing $file"
    out="$S/km/$name.tsv"
    if [[ -e "$out" ]]; then mv "$out" "$out.previous"; fi
    kmutate "$file.lsrk" --root . --fast "bash oracle/km.sh $group fast" \
        --run "bash oracle/km.sh $group full" --max 40 --jobs 2 --timeout 120 \
        --out "$out" > "$S/km/$name.log" 2>&1 || {
        tail -8 "$S/km/$name.log"
        test -s "$out" || exit 1
    }
    grep -E '^kmutate: .*40 seeded, [0-9]+ refused, 0 timed out,' "$S/km/$name.log"
    test "$(wc -l < "$out")" -eq 41
done
