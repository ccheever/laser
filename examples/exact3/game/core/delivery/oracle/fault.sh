#!/bin/bash
# Called in the core tree copied by kmutate. Use only inputs from this copy.
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
work=$(mktemp -d "${TMPDIR:-$CARGO_TARGET_DIR}/gc-fault.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work"
case ${1:-delivery} in
  registered)
    for file in records shapes values; do
        ln "${GC_DELIVERY_SHARED:-$PWD/shared}/$file.lsrk" "$work/"
    done
    cat delivery/registered.lsrk delivery/oracle/registered_cases.lsrk > "$work/trial.lsrk"
    ;;
  pending)
    xargs cat < base/join > "$work/trial.lsrk"
    (
        cd delivery
        xargs cat < join
        cat pending.lsrk
        # Repeat the real transfer helpers with a failing byte allocator.
        # Exercise refusal after an existing prefix without exhausting the host.
        sed -n '/^fn gc_pending_reserve(/,/^fn gc_pending_first(/{ /^fn gc_pending_first(/d; p; }' pending.lsrk |
            sed 's/gc_pending_/gc_pending_oom_/g; s/dst.push(0)/false/g'
        cat oracle/pending_cases.lsrk oracle/pending_replay.lsrk
        awk '/^pub fn test_gc_/ {name=$0} /return gc_delivery_replay\(/ {
            print name
            sub(/gc_delivery_replay/, "gc_pending_replay")
            print
            n++
        } END {if (n != 9) exit 1}' oracle/vectors.lsrk
    ) >> "$work/trial.lsrk"
    ;;
  delivery)
    xargs cat < base/join > "$work/trial.lsrk"
    (cd delivery && xargs cat < join && cat oracle/{replay,private,vectors}.lsrk) >> "$work/trial.lsrk"
    ;;
  base|garden|garden-wasm)
    xargs cat < base/join > "$work/trial.lsrk"
    cat delivery/loan.lsrk >> "$work/trial.lsrk"
    python3 delivery/oracle/base_replay.py >> "$work/trial.lsrk"
    if [[ $1 == garden* ]]; then
        cat base/roll_at.lsrk delivery/oracle/garden.lsrk >> "$work/trial.lsrk"
        python3 delivery/oracle/garden.py >> "$work/trial.lsrk"
    fi
    cat base/{chance_tests,section_tests}.lsrk oracle/base/blocks.lsrk delivery/oracle/{base_cases,edges}.lsrk >> "$work/trial.lsrk"
    ;;
  *) exit 2 ;;
esac
runner=$PWD/delivery/oracle/fault.mjs
cd "$work"
if [[ ${1:-delivery} == garden || ${FAULT_NATIVE:-0} == 1 ]]; then
    "$LASER" test trial.lsrk --target=native64
else
    awk '/^pub fn test_gc_/ {print "@export_abi"} {print}' trial.lsrk > exported.lsrk
    "$LASER" build exported.lsrk --lean --dev --target=wasm32 -o trial.wasm \
        --wasm-ld-arg -zstack-size=1048576
    # A flipped table-growth test can leave size stuck at zero. Limit
    # the Wasm execution only. The unmodified suite takes <1 CPU second.
    (ulimit -t 5; exec node "$runner")
fi
