#!/bin/sh
# Builds shuttle.dylib, and ends with 0 only if tools have shown, for every allowed input and every state, that each call
# stays within what it is handed, never stops the process, and ends. NOTES.md says what each step is for.
set -eu
cd "$(dirname "$0")"
laser=${LASER:-r/laser.py}
fail() { echo "not shown: $1" >&2; exit 1; }
rm -f shuttle.dylib
for tool in python3 clang nm otool awk; do command -v $tool > /dev/null || fail "$tool is missing"; done
[ -f "$laser" ] || fail "$laser is missing"
work=$(mktemp -d "$PWD/.verify.XXXXXX")
trap 'rm -rf "$work"' EXIT
LASER_CACHE=$work/cache                                 # nothing is known from before
LASER=$laser
export LASER LASER_CACHE
mkdir "$LASER_CACHE"

# 1. The prover can't look into C, instructions and other files, so there are none. build.sh asks for the same with
#    `--allow none`, which looks at the program and not at its lines.
if grep -nE '^[[:space:]]*(pub[[:space:]]+)?(extern|raw|use|open|fast)[[:space:]]' shuttle.lsr; then fail 'this would have to be believed'; fi

# 2. Every index, piece, sum, promise, loop and call in every function: 0 only if none is open and all were asked about.
python3 -B "$laser" stops shuttle.lsr --seconds 60 || fail 'the prover has something open'

# 3. The release build of the same file, with all checks left in. It is refused if anything asks for memory or calls C, if a
#    printer isn't 96 bytes, or if door.c and shuttle.lsr differ in what they take, as in who may write where.
sh build.sh "$work/shuttle.dylib" || fail 'it does not build'
#    One thing in Laser ships as something else than what is proved: `u8x16(xs, 0)`, for a piece `xs` that may have less than
#    16 bytes, loads all 16 if they are on one page. The C has a `short_` for each of these, and here is none. A control shows
#    that one would be seen.
as_c() { LASER_TURNS=1 python3 -B "$laser" build "$1" --allow none -o "$2" || fail "$1 does not become C"; }
mkdir "$work/control"
printf 'pub fn control(xs: u8[]) -> u8:\n\tlet v = u8x16(xs, 0)\n\treturn v[0]\n' > "$work/control/control.lsr"
as_c "$work/control/control.lsr" "$work/control/control.c"
as_c shuttle.lsr "$work/shuttle.c"
grep -q 'short_' "$work/control/control.c" || fail 'the control was not seen'
if grep -n 'short_' "$work/shuttle.c"; then fail 'a vector is loaded from a piece that may be shorter'; fi

# 4. The finished library. It has three functions for others, takes nothing from the system but what a stop needs and
#    what Clang makes of a copy, and has no place for variables.
cd "$work"
[ "$(nm -gjU shuttle.dylib | sort | tr '\n' ' ')" = '_ds_dip _ds_pull _ds_set ' ] || fail 'it exports something else'
nm -ju shuttle.dylib > taken
if grep -vxE '_(__stderrp|abort|fprintf|fputc|memcpy|memmove|memset|bzero)' taken; then fail 'it calls something else'; fi
otool -L shuttle.dylib | sed '1,2d' > links
if grep -v '^	/usr/lib/libSystem\.B\.dylib ' links; then fail 'it needs another library'; fi
otool -l shuttle.dylib > layout
grep -q 'segname __TEXT' layout || fail 'its layout cannot be read'
if grep -E 'segname __(DATA|DATA_DIRTY|OBJC.*)$' layout; then fail 'it has variables'; fi
if grep -E 'sectname __(mod_init_func|init_offsets|mod_term_func)' layout; then fail 'something runs before the first call'; fi

# 5. The three functions from door.c: each cuts its lengths to 32 bits and goes on to the one in shuttle.lsr, with no
#    other instruction. So no memory is touched there, and nothing stops or repeats.
otool -tvV shuttle.dylib > code
door() {                                                # door NAME REGISTER ...
	name=$1; shift
	want=$(for r in "$@"; do echo "mov $r, $r"; done; echo "b _shuttle_$name")
	have=$(awk -v at="_ds_$name:" '/^_/ { on = ($0 == at); next } on { $1 = ""; sub(/^ +/, ""); print }' code)
	[ "$have" = "$want" ] || fail "ds_$name in door.c does more than it should: $have"
}
door set w2
door pull w2 w4
door dip

cd ..
mv "$work/shuttle.dylib" shuttle.dylib
echo 'Shown: bounded memory, no stop, and an end, for every allowed call.'
