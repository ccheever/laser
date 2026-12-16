#!/usr/bin/env bash
set -euo pipefail
cd "${KMUTATE_ROOT:-$PWD}"
S=$(mktemp -d "${TMPDIR:-${CARGO_TARGET_DIR:?}}/audio-case.XXXXXXXX")
trap 'rm -rf "$S"' EXIT
export S
source oracle/prepare.sh
cat "$S/expand.lsrk" "$S/definitions.lsrk" $(cat modules) \
    oracle/replay.lsrk oracle/fixtures.lsrk oracle/digest.lsrk \
    oracle/audit.lsrk oracle/reference.lsrk oracle/storage.lsrk oracle/reasons.lsrk oracle/limits.lsrk oracle/scenes.lsrk oracle/challenges.lsrk oracle/schedules.lsrk oracle/windows.lsrk oracle/banks.lsrk >"$S/seed.lsrk"
if [[ ${AUDIO_WASM:-0} == 1 ]]; then
    source oracle/toolchain.sh
    cp oracle/digests.txt "$S/digests"
    "$LASER" build "$S/seed.lsrk" --lean --release --target=wasm32 \
        --wasm-ld-arg -zstack-size=8388608 -o "$S/suite.wasm"
    node oracle/wasm.mjs
elif [[ -n ${AUDIO_PILOT:-} ]]; then
    "$AUDIO_PILOT" "$S/seed.lsrk"
else
    export GA_CLANG="${GA_CLANG:-$(command -v clang)}"
    export PATH="$PWD/oracle:$PATH"
    "$LASER" test "$S/seed.lsrk"
fi
