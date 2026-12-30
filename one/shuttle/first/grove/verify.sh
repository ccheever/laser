#!/bin/sh
# Builds shuttle.dylib from shuttle.lsr and door.c. It ends with 0, and leaves the library here, only if it is shown for
# every input and every state that a call reaches no memory but its own, never stops the program, and ends.
set -eu
cd "$(dirname "$0")"
rm -f shuttle.dylib
fail() { echo "not shown: $1"; exit 1; }
for tool in python3 clang nm otool mktemp grep; do
    command -v "$tool" > /dev/null || fail "there is no $tool"
done
[ "$(uname -sm)" = 'Darwin arm64' ] || fail 'this is about Arm64 macOS'
LASER=${LASER:-r/laser.py}
[ -f "$LASER" ] || fail "there is no $LASER"
LASER=$(cd "$(dirname "$LASER")" && pwd)/$(basename "$LASER")
work=$(mktemp -d "$PWD/.verify.XXXXXX")
trap 'rm -rf "$work"' EXIT
LASER_CACHE=$work/cache                                     # nothing is known from before
export LASER LASER_CACHE
cp shuttle.lsr door.c build.sh shipped.py "$work"           # so what is asked about is what is built
cd "$work"

# 1. Every check, loop and call of every function. 1 if anything is open or out of time, 2 if nobody could ask.
python3 -B "$LASER" stops shuttle.lsr --seconds 120 > said 2>&1 || { cat said; fail 'something is open'; }
cat said
grep -q '^\([1-9][0-9]*\) of \1 functions fail no check, whatever they are given' said || fail 'not all functions were asked about'
if grep -E '^Open|This holds only if|believe|nobody (looks|looked|asked)' said; then fail 'something is taken on its word'; fi

# 2. The release build of the same files, with every check left in. It refuses `extern` and `raw`, and whatever asks for memory.
sh build.sh "$work/shuttle.dylib" || fail 'it does not build'

# 3. What became of it in C and in the machine code.
LASER_TURNS=1 python3 -B "$LASER" build shuttle.lsr --allow none -o shuttle.c || fail 'there is no C'
python3 -B "$LASER" build shuttle.lsr -o shuttle.h || fail 'there is no header'
python3 -B shipped.py shuttle.c shuttle.h shuttle.dylib || exit 1

mv shuttle.dylib ..
echo 'Shown for every input: each access is in place, no call stops, and every call ends. The library is shuttle.dylib.'
