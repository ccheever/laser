# The default check verifies the recorded sweep against the inputs it used.
# An explicit rerun rebuilds every mutated copy.
set -eu
export STEPS_WORK="$here"
python3 "$dir/../oracle/join.py" "$here/mutation" lex tree members cursor
cp "$here/mutation/joined.lsrk" "$here/prefix.lsrk"
cd "$dir"
for f in $(cat sources.txt); do
    export STEPS_FILE="$f"
    cp "$f" "$here/"
    count=1
    run='python3 -B oracle/trial.py'
    case "$f" in
        gestures.lsrk) count=2 ;;
        entry.lsrk|state.lsrk) count=8; run="$run && node oracle/limits.js trial.wasm" ;;
    esac
    # kmutate also returns nonzero for an equivalent survivor. The audit
    # requires the full result set and matches every survivor by source.
    kmutate "$f" --root . --run "$run" --seed 1017 --max "$count" --out "$here/mutation/$f.tsv" || test -s "$here/mutation/$f.tsv"
done
cd "$here"
python3 "$dir/oracle/audit.py" rerun
