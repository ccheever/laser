#!/usr/bin/env bash
# kmutate runs this from the mutated copy. The runner is built once
# against the current Rust oracle and sees each new K archive at link time.
set -euo pipefail
ulimit -c 0
while read -r file; do cat "$file.lsrk"; echo; done < order > gm.lsrk
if [[ -f "$S/include-boundaries" ]]; then
    cat tests.lsrk boundaries.lsrk >>gm.lsrk
fi
"$LASER" build gm.lsrk --dev --lean --target=native64 --static-lib libgm.a > build.log
read -ra libs < "$S/native-libs"
clang "$S/librunner.a" libgm.a "${libs[@]}" -o run
exec ./run
