#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${KMUTATE_ROOT:-} ]]; then
    # kmutate runs both stages in the same disposable directory.
    if [[ ${1:-} == fast || ! -x ./replay ]]; then
        python3 -B oracle/focus.py . "$group/.."
        cat "$here/limits.lsrk" >>norm.lsrk
        "$LASER" build norm.lsrk --dev --lean --force-all-checks --emit-abi abi --static-lib libnorm.a >build.log
        cc -I. -ffp-contract=off oracle/replay.c libnorm.a -lm -o replay
    fi
    vectors="$here/loans.bin"
    if [[ ${1:-} == fast ]]; then vectors="$here/fast.bin"; fi
    python3 -c 'import subprocess,sys;sys.exit(subprocess.run(["./replay",sys.argv[1]],timeout=120).returncode)' "$vectors"
    exit
fi
python3 -B "$group/oracle/sweep.py" "$@"
