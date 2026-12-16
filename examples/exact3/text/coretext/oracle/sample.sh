#!/bin/bash
# kmutate copies this whole directory before each single-fault run.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d "${TMPDIR:-$(python3 -c 'import tempfile;print(tempfile.gettempdir())')}/ct-sample.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
{
    bash oracle/join.sh
    sed '/^from /d' shared/tests/client.lsrk; cat oracle/replay.lsrk oracle/face_cases.lsrk oracle/sample_limits.lsrk
    python3 oracle/pressure.py
    python3 oracle/embed.py oracle/utf.bin.gz
} | sed '/^pub fn test_/i\
@export_abi
' >"$tmp/ctsample.lsrk"
cd "$tmp"
"$LASER" build ctsample.lsrk --dev --lean --emit-abi . --static-lib libsample.a
{
    echo '#include "ctsample.h"'
    echo '#include <stdio.h>'
    echo '#include <unistd.h>'
    echo 'int main(void) { alarm(10); bool result;'
    sed -n 's/^pub fn \(test_[a-zA-Z0-9_]*\)().*/if (laser_\1(\&result)) return 2; if (!result) {puts("\1");return 1;}/p' ctsample.lsrk
    echo 'return 0;}'
} > test.c
grep -q 'laser_test_' test.c
clang -ffp-contract=off test.c libsample.a -lm -o sample
./sample
