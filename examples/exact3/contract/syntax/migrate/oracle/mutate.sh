export MG_ROOT="$PWD"
mkdir -p mutation
(
  cd "$dir"
  while IFS= read -r unit; do
    result="$MG_ROOT/mutation/$unit.tsv"
    kmutate "$unit" --root . --run 'python3 -B oracle/mutant.py' --max 2 --seed 1741 --out "$result" || test -s "$result"
  done <sources.txt
)
