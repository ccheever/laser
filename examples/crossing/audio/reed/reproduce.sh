#!/bin/sh
set -eu
cd "$(dirname "$0")"
export LASER_LEAN_CHECK="$PWD/../freeze/laser-lean-check"
export LASER_CACHE_DIR="$PWD/cache"
export TMPDIR="$PWD"
../freeze/laser build history.lsrk --symbol-prefix reed_ --release --emit-abi native --static-lib native/lib.a --json > build.json
../freeze/laser verify history.lsrk --lean --explain --json > verify.json
clang -O3 -std=c11 -I native test.c native/lib.a -o test
./test > test.log
clang -O1 -g -std=c11 -fsanitize=address,undefined -fno-sanitize-recover=all -I native test.c native/history.c -o test-sanitized
./test-sanitized > sanitized.log
clang -O1 -g -std=c11 -fsanitize=address,undefined -fno-sanitize-recover=all -I native memory.c native/history.c -o memory-sanitized
./memory-sanitized > memory.log
nm -u native/lib.a > native/undefined.txt
otool -tvV native/lib.a > native/disassembly.txt
../freeze/laser query region history.lsrk scalar.lsrm --replay clip.cases --strict --json > scalar-query.json
../freeze/laser test-region history.lsrk scalar.lsrm --replay clip.cases --exact-body --json > scalar-native-final.json
../freeze/laser query region history.lsrk synthesized.lsrm --replay clip.cases --strict --json > synthesized-query.json
../freeze/laser test-region history.lsrk synthesized.lsrm --replay clip.cases --exact-body --json > synthesized-native.json
