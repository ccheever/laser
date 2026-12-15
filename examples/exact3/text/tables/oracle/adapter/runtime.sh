#!/bin/bash
# Keep the same adapter and constants. Relink its unit tests against K
# with a wrong length or element. Each defect must reach the Rust test.
set -eu
cd "$TMPDIR"
for defect in length element start; do
    mkdir "$defect"
    case "$defect" in
        length) sed 's/if tag==0: return 1/if tag==0: return 0/' tables.lsrk ;;
        element) sed 's/if i==0: return tt_script(cp)/if i==0: return TT_INVALID/' tables.lsrk ;;
        start) sed 's/if tag==0: return tt_script(cp)/if tag==0: return TT_INVALID/' tables.lsrk ;;
    esac > "$defect/tables.lsrk"
    (
        cd "$defect"
        "$LASER" build tables.lsrk --release --lean --target=native64 --emit-abi mutant > build.log
        clang -std=c11 -O3 -ffp-contract=off -c mutant/tables.c -o tables.o
        llvm-ar rcsD libtables.a tables.o
        rustc --edition=2021 --test ../integrated/text/tables/src/lib.rs -L native=. -o probe
        if ./probe script_and_extensions > test.log 2>&1; then exit 1; fi
        grep -q 'script_and_extensions ... FAILED' test.log
        echo "Adapter refused $defect mutation"
    )
done
