#!/bin/sh
# ./run.sh COMPILER [ROUNDS]: many small JSON documents with a plain malloc, with the store in pieces.h and with an arena, and then what other says about memory are worth. COMPILER is the folder with laser.py.
# huge.c is for Linux, and nothing here runs it.
set -e
R=$(cd "$1" && pwd); N=${2:-101}; cd "$(dirname "$0")"; D=$(mktemp -d); mkdir "$D/t"; python3 -B ../../json/race/texts.py "$D/t" > "$D/sizes"
python3 -B "$R/laser.py" build ../../json/tuned/json.lsr -o "$D/json.c"
c() { clang -w -O3 -mllvm -vectorize-slp=false -fno-builtin-memset -DNO_SLP -fno-strict-aliasing -ffp-contract=off -fno-stack-protector -shared -fPIC -fvisibility=default "$@" "$D/json.c"; }
c -DPLAIN_PIECES -o "$D/plain.dylib"; cp "$D/plain.dylib" "$D/again.dylib"; c -o "$D/store.dylib"; c -include arena.h -o "$D/arena.dylib"
clang -w -O2 many.c -o "$D/many"; clang -w -O2 dot.c -o "$D/dot"; clang -w -O3 -mcpu=apple-m4 mem.c -o "$D/mem"
python3 -B "$R/laser.py" build dot.lsr -o "$D/dot.dylib"
"$D/many" "$D/plain.dylib" "$D/again.dylib" "$D/store.dylib" "$D/t" $N > "$D/store.txt"; python3 -B ratio.py "$D/store.txt" control store
"$D/many" "$D/store.dylib" "$D/again.dylib" "$D/arena.dylib" "$D/t" $N > "$D/arena.txt"; echo "against the store:"; python3 -B ratio.py "$D/arena.txt" plain arena
"$D/dot" "$D/dot.dylib" > "$D/dot.txt"; echo "f32 against floats of 16 bits, in S:"; python3 -B ratio.py "$D/dot.txt" control half
"$D/mem" $N > "$D/mem.txt"; echo "in C:"; python3 -B ratio.py "$D/mem.txt" control other
rm -r "$D"; uptime
