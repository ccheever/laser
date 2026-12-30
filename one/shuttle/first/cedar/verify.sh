#!/bin/sh
# Builds shuttle.dylib, and ends with 0 only if it is shown, for every allowed call after every allowed history,
# that memory is only reached where it may be, that nothing stops the process, and that the call ends.
set -eu
cd "$(dirname "$0")"
laser=${LASER:-r/laser.py}                                  # or LASER=elsewhere/laser.py sh verify.sh
[ -n "${LASER:-}" ] || [ -f "$laser" ] || laser=../r/laser.py
rm -f shuttle.dylib
LASER_CACHE=$(mktemp -d "$PWD/.verify.XXXXXX")              # nothing is known from before
export LASER_CACHE
trap 'rm -rf "$LASER_CACHE"' EXIT
not_shown() { echo "not shown: $1" >&2; exit 1; }

# What the prover doesn't look into, or takes for granted, isn't there: code from elsewhere, instructions by hand,
# second bodies, functions that stop in the middle, other threads, and memory that is read before it is written.
code=$(sed 's,//.*,,' shuttle.lsr)
if printf '%s\n' "$code" | grep -nE '^[[:space:]]*(extern|raw|use|open|fast)[[:space:]]|(^|[^[:alnum:]_])(unset|wait|shared|tasks|at once)([^[:alnum:]_]|$)'; then
    not_shown 'this would have to be believed'
fi

# Each check, fact, loop and call in each function: 1 if one is open or out of time, 2 if nobody could ask.
python3 -B "$laser" stops shuttle.lsr --seconds 60 || not_shown 'the list above'

# The same source. It is refused if it leads to C or asks for memory, or if its interface isn't that of SPEC.md.
library=$LASER_CACHE/shuttle.dylib
LASER=$laser sh build.sh "$library" || not_shown 'there is no library'

# What the finished library takes from others: what a stop needs, and what Clang makes of copies. No memory.
nm -u "$library" > "$LASER_CACHE/taken"
if grep -vxE '_(__stderrp|abort|fprintf|fputc|memcpy|memmove|memset|bzero)' "$LASER_CACHE/taken"; then
    not_shown 'the library calls something else'
fi
[ "$(nm -gjU "$library" | sort | tr '\n' ' ')" = '_ds_dip _ds_pull _ds_set ' ] || not_shown 'it offers something else'
# No segment that can be written, so there are no global variables.
size -m "$library" > "$LASER_CACHE/segments"
grep -q '^Segment __TEXT:' "$LASER_CACHE/segments" || not_shown 'nobody could look at the segments'
if grep '^Segment' "$LASER_CACHE/segments" | grep -vE '^Segment __(TEXT|DATA_CONST|LINKEDIT):'; then
    not_shown 'the library has global variables'
fi

mv "$library" shuttle.dylib
echo 'Shown for every allowed call: memory only where it may be, no stop, and an end. shuttle.dylib is built.'
