set -eu
if [ -n "${KMUTATE_ROOT:-}" ]; then
    python3 -B oracle/focus.py . "$group/.."
    cat "$here/limits.lsrk" >>norm.lsrk
    "$LASER" build norm.lsrk --dev --lean --force-all-checks --emit-abi abi --static-lib libnorm.a >build.log
    cc -I. -ffp-contract=off oracle/replay.c libnorm.a -lm -o replay
    python3 -c 'import subprocess,sys;sys.exit(subprocess.run(["./replay",sys.argv[1]],timeout=45).returncode)' "${NORM_LOANS:-$here/loans.bin}"
    exit
fi
cd "$group"
mkdir -p "$here/mutations"
for path in $(cat sources.txt); do
    kmutate "$path" --root . --jobs "${NORM_JOBS:-2}" --max "${NORM_MUTATIONS:-2}" --seed 41 --run 'bash oracle/mutate.sh' --out "$here/mutations/$path.tsv" || [ -s "$here/mutations/$path.tsv" ]
done
