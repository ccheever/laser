#!/bin/sh
# Builds shuttle.dylib, and ends with 0 only if tools have shown, for every allowed call after every allowed history, that
#   1. it reaches memory only in what it was lent and in its own stack, and never writes to p,
#   2. nothing in it can stop the process, and
#   3. it ends.
# NOTES.md says how each of them follows. shuttle.dylib is here afterwards only if all of it was shown.
set -eu
cd "$(dirname "$0")"
LC_ALL=C
export LC_ALL

not_shown() {
    echo "NOT SHOWN: $1" >&2
    exit 1
}
# only FILE PATTERN: there are lines in FILE, and all of them are like PATTERN. A tool that is missing is a no.
only() {
    all=$(grep -c '' "$1") && like=$(grep -cxE "$2" "$1") && [ "$all" = "$like" ]
}

rm -f shuttle.dylib
work=$(mktemp -d "$PWD/.verify.XXXXXX")
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM
LASER_CACHE=$work/cache                                     # nothing is known from an earlier run
export LASER_CACHE

# One file, no C and no instructions by hand, which the prover would have to believe, and nothing that it doesn't look at.
# `unset` is a place in the stack that nobody has written yet: for the prover that is just any value.
none() {                                                    # none -E PATTERN: no line of shuttle.lsr has it, but for comments
    [ "$(sed 's|//.*||' shuttle.lsr | grep -c "$@" || :)" = 0 ]
}
none -E '^[[:space:]]*(extern|raw)[[:space:]]' || not_shown 'shuttle.lsr has something that is extern or raw'
none -wE 'use|open|wait|unset|shared' || not_shown 'shuttle.lsr has the word use, open, wait, unset or shared'

# Each index, piece, view, sum, change of size, fact, loop and circle of calls in every function, for everything that the
# function may be handed. This ends with 0 only if nothing is open and every function was asked about.
python3 -B "${LASER:-r/laser.py}" stops shuttle.lsr --seconds 60 || not_shown 'a check may fail, or a call may not end'

# The same source becomes the library, with all its checks, and with the promise that nothing asks for memory.
sh build.sh "$work"
lib=$work/shuttle.dylib

# The way in from C. ds_set and ds_pull only clear the upper halves of the registers with lengths and jump to Laser. That
# touches no memory, can't fail and ends. ds_dip is Laser's own.
code() {                                                    # the instructions of a function up to its first jump
    otool -tVX -p "_$1" "$lib" | awk 'NR > 1 { $1 = $1; print } $1 == "b" { exit }'
}
code ds_set > "$work/set"
code ds_pull > "$work/pull"
set_door=$(sed -n '2s/^b _//p' "$work/set")
pull_door=$(sed -n '3s/^b _//p' "$work/pull")
[ "$(cat "$work/set")" = "mov w2, w2
b _$set_door" ] || not_shown 'ds_set does something else than to clear the upper half of n'
[ "$(sort "$work/pull")" = "b _$pull_door
mov w2, w2
mov w4, w4" ] || not_shown 'ds_pull does something else than to clear the upper halves of n and cap'

# What Laser takes there: 96 bytes to change, bytes to read with their number, and for ds_pull bytes to change with theirs.
name='[A-Za-z_][A-Za-z_0-9]*'
s="uint8_t $name\[96\]"
p="const uint8_t \*$name, size_t $name"
grep '(.*;' "$work/parts/doors.h" > "$work/doors"
only "$work/doors" "int32_t ($set_door\($s, $p\)|$pull_door\($s, $p, uint8_t \*$name, size_t $name\)|ds_dip\($s, uint16_t $name\));" &&
    [ "$(sort -u "$work/doors" | grep -c '')" = 3 ] || not_shown 'the functions in shuttle.lsr take something else than SPEC.md says'

# What is in the library: the three functions, constants, and no place for anything that changes or runs by itself.
nm -gUj "$lib" | sort > "$work/exports"
[ "$(cat "$work/exports")" = '_ds_dip
_ds_pull
_ds_set' ] || not_shown 'the library offers something else than the three functions'
size -m "$lib" | sed -nE 's/^(Segment|[[:space:]]+Section) (__[A-Za-z_]+).*/\2/p' > "$work/parts/names"
only "$work/parts/names" '__(TEXT|DATA_CONST|LINKEDIT|text|stubs|auth_stubs|cstring|const|unwind_info|got|auth_got)' ||
    not_shown 'the library has a section that could change or run by itself'

# What it takes from the system: only what a failed check would use, and what copies and clears bytes for Clang.
nm -uj "$lib" > "$work/imports"
only "$work/imports" '_(__stderrp|abort|fprintf|fputc|memcpy|memmove|memset|bzero)' || not_shown 'the library calls something else'
otool -LX "$lib" | awk '{ print $1 }' > "$work/libraries"
only "$work/libraries" '@rpath/shuttle\.dylib|/usr/lib/libSystem\.B\.dylib' || not_shown 'the library needs another one'

mv "$lib" shuttle.dylib
echo 'SHOWN for every allowed call: it stays in the memory that it was lent, nothing stops the process, and it ends.'
shasum -a 256 shuttle.dylib
