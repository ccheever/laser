#!/usr/bin/env bash
# Run in a disposable kmutate copy. The native K replay checks every
# script in the committed corpus, followed by every direct K test.
set -euo pipefail
out=$(mktemp -d "${TMPDIR:?}/sweep.XXXXXXXX")
trap 'rm -rf "$out"' EXIT
mode=${1:-full}
case $mode in
    seeded) cp "$2" "$out/replay.lsrk" ;;
    fast|full)
        cat vendor/base/text.lsrk types.lsrk audio.lsrk placement.lsrk view.lsrk scale.lsrk anchors.lsrk bytes.lsrk queue.lsrk record.lsrk interface.lsrk > "$out/replay.lsrk" ;;
    *) exit 2 ;;
esac
cat oracle/{ledger,replay,player}.lsrk >> "$out/replay.lsrk"
if [[ $mode == full ]]; then cat tests/*.lsrk >> "$out/replay.lsrk"; fi
gzip -dc oracle/vectors.gz > "$out/answers"
cd "$out"
"$LASER" build replay.lsrk --dev --lean --target=native64 --emit-abi abi --static-lib libreplay.a > build.log
cat > main.c <<'C'
#include "replay.h"
#include <stdio.h>
#include <stdlib.h>
int main(void) {
    FILE *f = fopen("answers", "rb");
    if (!f || fseek(f, 0, SEEK_END)) return 2;
    long n = ftell(f);
    if (n <= 0 || n > UINT32_MAX) return 2;
    rewind(f);
    unsigned char *data = malloc(n);
    if (!data || fread(data, 1, n, f) != n) return 2;
    uint32_t mismatch = 0;
    uint32_t status = laser_gh_replay((LaserSliceU8){data,n}, &mismatch);
    if (status) return 1;
    if (mismatch) return 42;
    bool ok;
#define CHECK(test) if (test(&ok) || !ok) return 1;
C
sed -nE 's/^pub fn (test_[A-Za-z0-9_]+)\(.*/CHECK(laser_\1)/p' replay.lsrk >> main.c
echo 'return 0; }' >> main.c
clang -std=c11 -ffp-contract=off -Iabi main.c libreplay.a -lm -o run
./run
