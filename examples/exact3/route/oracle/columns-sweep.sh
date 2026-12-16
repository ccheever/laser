set -euo pipefail
source "$(dirname "$0")/env.sh"
mkdir -p "$S/columns-km"
for name in "${@:-}"; do
    case "$name" in
        columns) fast=reader ;;
        settled) fast=provider ;;
        *) echo "usage: bash oracle/columns-sweep.sh columns settled" >&2; exit 2 ;;
    esac
    output="$S/columns-km/$name"
    kmutate "shared/$name.lsrk" --root . --max 40 --jobs 2 --timeout 120 \
        --fast "bash oracle/columns.sh $fast" --run 'bash oracle/columns.sh full' \
        --out "$output.tsv" > "$output.log" 2>&1 || {
            grep -q '40 seeded,' "$output.log" || { tail -10 "$output.log"; exit 1; }
        }
    grep -E '40 seeded, [0-9]+ refused, 0 timed out,' "$output.log"
    test "$(wc -l < "$output.tsv")" -eq 41
done
