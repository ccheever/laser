set -eu
src=$(cd "$(dirname "$BASH_SOURCE")/.." && pwd)
export CS_AUDIT=$PWD
for name in "$@"; do
    kmutate "$src/$name.lsrk" --root "$src" --max 12 --seed 41 --jobs 2 \
      --out "$CS_AUDIT/$name.tsv" --run "python3 -B oracle/audit.py $name" > "$name.log" 2>&1 || { tail -15 "$name.log"; failed=1; }
    tail -4 "$name.log"
done
exit "${failed:-0}"
