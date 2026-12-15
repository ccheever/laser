# The runner uses a fresh source copy per fault and frozen input frames.
export DECL_VECTORS="$here"
export DECL_LIMITS="$group/oracle/capacity.sha256"
mkdir -p "$here/mutations"
(
    cd "$group"
    run='if [ -n "${DECL_SHELL_ENV:-}" ]; then . "$DECL_SHELL_ENV"; fi; python3 oracle/mutant.py'
    while read -r file; do
        kmutate "$file" --root . --run "$run" --max 1 --seed 1 --out "$here/mutations/$file.tsv"
    done <sources.txt
) >"$here/mutations.log" 2>&1
