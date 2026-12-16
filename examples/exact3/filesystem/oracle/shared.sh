set -eu
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
cp shared/fs_directory.lsrk oracle/row_probe.lsrk "$d/"
"$LASER" build "$d/row_probe.lsrk" --release --lean --emit-abi "$d/abi"
clang -std=c11 -O2 -ffp-contract=off -I "$d/abi" "$d/abi/"*.c -xc - -o "$d/probe" <<'C'
#include "row_probe.h"
#include <assert.h>

int main(void) {
    for (unsigned n = 0; n <= 3; n++) {
        Directory backing[3] = {0};
        backing[2].fd = 99;
        LaserMutRows_Directory rows = {backing, n};
        bool ok = false;
        assert(laser_fs_client(rows, &ok) == 0 && ok);
        assert(backing[0].fd == 0 && backing[1].fd == 0 && backing[2].fd == 99);
    }
}
C
"$d/probe"
echo "4 imported Directory walks passed"
