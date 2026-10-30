#!/bin/sh
# @ref LLP 0002.003#37-linux-on-arm64 — repeat deployment checks and span equality in the Linux VM
# Bundle layout: arm-b, arm-d-s3, arm-d-s4v2, optional arm-d-{s4homes,s4recipe,s4lite,inline,promote,clean,tune,shape},
# dev/* inputs, goldens/{public,withheld}/*.{exact,jsonl}. No Node/Python needed.
set -u
if [ "$#" -ne 1 ]; then
    echo "usage: sh linux-check.sh BUNDLE_DIRECTORY" >&2
    exit 2
fi
case $1 in /*) bundle=$1 ;; *) bundle=./$1 ;; esac
bundle=$(CDPATH= cd "$bundle" && pwd -P) || exit 2
case $(uname -s):$(uname -m) in
    Linux:aarch64|Linux:arm64) ;;
    *) echo "run this check on Linux Arm64" >&2; exit 2 ;;
esac
for name in arm-b arm-d-s3 arm-d-s4v2; do
    if [ ! -x "$bundle/$name" ]; then
        echo "missing executable: $bundle/$name" >&2
        exit 2
    fi
done
for dir in dev goldens/public goldens/withheld; do
    if [ ! -d "$bundle/$dir" ]; then
        echo "missing directory: $bundle/$dir" >&2
        exit 2
    fi
done
scratch=${TMPDIR:-/tmp}/arm-d-linux-check-$$
(umask 077 && mkdir "$scratch") || exit 2
trap 'rm -rf "$scratch"' 0
trap 'exit 2' 1 2 3 15
failures=0
comparisons=0
goldens=0
dev_inputs=0
arms=0
fail() {
    echo "FAIL: $*" >&2
    failures=$((failures + 1))
}
run() {
    if "$@" > "$scratch/out" 2> "$scratch/err"; then
        return 0
    fi
    cat "$scratch/err" >&2
    fail "execution: $*"
    return 1
}

# arm (b) has no --image-info or --goldens mode: independently compare its
# projected JSONL with every stored golden, before using it as the span oracle.
for split in public withheld; do
    count=0
    for input in "$bundle/goldens/$split/"*.exact; do
        [ -f "$input" ] || continue
        count=$((count + 1))
        goldens=$((goldens + 1))
        if run "$bundle/arm-b" --project "$input"; then
            cmp "$scratch/out" "${input%.exact}.jsonl" || fail "arm-b golden: $input"
        fi
    done
    [ "$count" -gt 0 ] || fail "no goldens in $split"
done
for image in s3 s4v2 s4homes s4recipe s4lite inline promote clean tune shape; do
    binary=$bundle/arm-d-$image
    [ -f "$binary" ] || continue
    if [ ! -x "$binary" ]; then
        fail "not executable: $binary"
        continue
    fi
    arms=$((arms + 1))
    if run "$binary" --image-info; then
        cat "$scratch/err" >&2
        cat "$scratch/out"
        # Explicitly reject accidentally copied packaging fixtures.
        case $(cat "$scratch/out") in
            *'"standin":false'*) ;;
            *) fail "$binary is not a real-image build" ;;
        esac
    fi
    if run "$binary" --goldens "$bundle/goldens"; then
        cat "$scratch/out"
    fi
done

compare_input() {
    input=$1
    if ! run "$bundle/arm-b" --spans "$input"; then return; fi
    cp "$scratch/out" "$scratch/baseline" || exit 2
    for image in s3 s4v2 s4homes s4recipe s4lite inline promote clean tune shape; do
        binary=$bundle/arm-d-$image
        [ -x "$binary" ] || continue
        comparisons=$((comparisons + 1))
        if run "$binary" --spans "$input"; then
            cmp "$scratch/baseline" "$scratch/out" || fail "$image span mismatch: $input"
        fi
    done
}
for input in "$bundle/dev/"* "$bundle/dev/".[!.]* "$bundle/dev/"..?*; do
    [ -f "$input" ] || continue
    dev_inputs=$((dev_inputs + 1))
    compare_input "$input"
done
[ "$dev_inputs" -gt 0 ] || fail "no dev inputs"
for split in public withheld; do
    for input in "$bundle/goldens/$split/"*.exact; do
        [ -f "$input" ] || continue
        compare_input "$input"
    done
done
echo "Linux Arm64: $arms images, $dev_inputs dev inputs, $goldens goldens, $comparisons span comparisons, $failures failures"
[ "$failures" -eq 0 ]
