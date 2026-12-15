#!/usr/bin/env bash
set -euo pipefail
cd "${KMUTATE_ROOT:-$PWD}"
S=$(mktemp -d "${TMPDIR:-${CARGO_TARGET_DIR:?}}/audio-case.XXXXXXXX")
trap 'rm -rf "$S"' EXIT
export S
source oracle/prepare.sh
cat "$S/expand.lsrk" "$S/definitions.lsrk" $(cat modules) \
    oracle/replay.lsrk oracle/fixtures.lsrk oracle/digest.lsrk \
    oracle/reference.lsrk oracle/storage.lsrk oracle/reasons.lsrk oracle/limits.lsrk >"$S/seed.lsrk"
if [[ -n ${AUDIO_PILOT:-} ]]; then
    "$AUDIO_PILOT" "$S/seed.lsrk"
else
    "$LASER" test "$S/seed.lsrk"
fi
