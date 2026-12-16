set -eu
d=$(mktemp -d "$TMPDIR/command.XXXXXX")
cat schedule.lsrk passes.lsrk oracle/pass_test.lsrk >"$d/command.lsrk"
"$LASER" test "$d/command.lsrk" --json
if [[ ${1:-} == abi ]]; then
    export W=$d
    cat schedule.lsrk passes.lsrk >"$W/pass.lsrk"
    "$LASER" build "$W/pass.lsrk" --release --lean --emit-abi "$W/abi" --static-lib "$W/libpass.a" --json >"$W/log"
    rustc --edition 2021 -L "$W" -lstatic=pass oracle/pass_empty.rs -o "$W/empty"
    "$W/empty"
fi
