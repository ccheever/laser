set -eu
export STEPS_WORK="$here"
python3 "$dir/../oracle/join.py" "$here/mutation" lex tree members cursor
cp "$here/mutation/joined.lsrk" "$here/prefix.lsrk"
cd "$dir"
trial() {
    export STEPS_FILE="$1"
    cp "$1" "$here/"
    local count=1
    if [[ "$1" == gestures.lsrk ]]; then count=2; fi
    kmutate "$1" --root . --run 'python3 -B oracle/trial.py' --seed 1017 --max "$count" --out "$here/mutation/$1.tsv"
}
prev=
result=0
for f in ${STEPS_FILES:-$(cat sources.txt)}; do
    if [[ -z "$prev" ]]; then
        trial "$f" &
        prev=$!
    else
        trial "$f" || result=1
        wait "$prev" || result=1
        prev=
    fi
done
if [[ -n "$prev" ]]; then wait "$prev" || result=1; fi
cd "$here"
python3 "$dir/oracle/audit.py"
