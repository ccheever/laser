set -eu
mkdir -p "$here/mutations"
export EX_ORACLE="$here/mutations"
cp "$g/oracle/replay.py" "$EX_ORACLE"
python3 "$src/oracle/join.py" "$EX_ORACLE" lex tree members cursor
cp "$EX_ORACLE/joined.lsrk" "$EX_ORACLE/prefix.lsrk"
cat > "$EX_ORACLE/run.sh" <<'CMD'
set -e
cp oracle/vectors.txt oracle/grammar.out oracle/surface.out .
source oracle/fault.sh
CMD
failed=0
for file in ${EX_FILES:-$(cat "$g/sources.txt")}; do
    echo "$file"
    kmutate "$g/$file" --root "$g" --run 'bash "$EX_ORACLE/run.sh"' --max "${EX_MAX:-2}" --seed 20261215 --out "$EX_ORACLE/$file.tsv" || failed=1
done
exit "$failed"
