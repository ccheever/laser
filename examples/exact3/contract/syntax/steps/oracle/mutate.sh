# The working directory holds Rust-checked wire images for both corpora.
set -eu
export STEPS_WORK="$here"
python3 "$dir/../oracle/join.py" "$here/mutation" lex tree members cursor
cp "$here/mutation/joined.lsrk" "$here/prefix.lsrk"
cd "$dir"
sweep_file() {
    local f=$1 count=2
    export STEPS_FILE="$f"
    cp "$f" "$here/"
    case "$f" in
        json.lsrk|midi.lsrk|gestures.lsrk) count=4 ;;
        entry.lsrk|state.lsrk) count=8 ;;
    esac
    # Require the entire TSV and match every survivor in audit.py.
    kmutate "$f" --root . --run 'python3 -B oracle/trial.py' --seed 1017 --max "$count" --out "$here/mutation/$f.tsv" || test -s "$here/mutation/$f.tsv"
}
prev=
for f in $(cat sources.txt); do
    if [[ -z "$prev" ]]; then
        sweep_file "$f" &
        prev=$!
    else
        sweep_file "$f"
        wait "$prev"
        prev=
    fi
done
if [[ -n "$prev" ]]; then wait "$prev"; fi
cd "$here"
python3 "$dir/oracle/audit.py" rerun
