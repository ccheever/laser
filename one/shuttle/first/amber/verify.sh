#!/bin/sh
# Builds shuttle.dylib, and ends with 0 only if it is shown for every call that SPEC.md allows that it stays within
# the memory it is handed, that it never stops, and that it ends. NOTES.md says how that follows.
set -eu
cd "$(dirname "$0")"
unset LASER_LEVEL LASER_PROOFS LASER_TURNS CPATH C_INCLUDE_PATH 2>/dev/null || true
laser=${LASER:-r/laser.py}
[ -f "$laser" ] || laser=../r/laser.py                      # as example/ has it
LASER=$laser; export LASER
rm -f shuttle.dylib
work=$(mktemp -d "$PWD/.verify.XXXXXX")
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM
export LASER_CACHE="$work/cache"                            # nothing is known from before
refuse() { echo "not shown: $*"; exit 1; }

# 1. Each check, loop and call in each function of shuttle.lsr. Anything but 0 means that something is open, refused, out of time or not asked.
python3 -B "$laser" stops shuttle.lsr --seconds 60 || refuse 'the prover leaves something open'

# 2. door.c hands on what it is given, and does nothing else. Names, spaces and comments are free.
python3 -I - door.c <<'END' || refuse 'door.c does more than hand on its parameters'
import re, sys
text = re.sub(r'/\*.*?\*/|//[^\n]*', ' ', open(sys.argv[1]).read(), flags=re.S)
lines = [' '.join(line.split()) for line in text.split('\n') if line.strip()]
if '\\' in text or '??' in text: sys.exit(1)
word = r'(?!core_|ds_)([A-Za-z_]\w*)'
rule = [r'#define ds_(set|pull|dip) core_\1'] * 3 + [r'#include "core\.c"'] + [r'#undef ds_(?:set|pull|dip)'] * 3 + [
    r'#pragma GCC visibility push\(default\)',
    r'int32_t ds_set\(uint8_t \*%s, const uint8_t \*%s, uint32_t %s\) \{ return core_set\(\(void \*\)\1, \2, \3\); \}' % ((word,) * 3),
    r'int32_t ds_pull\(uint8_t \*%s, const uint8_t \*%s, uint32_t %s, uint8_t \*%s, uint32_t %s\) '
    r'\{ return core_pull\(\(void \*\)\1, \2, \3, \4, \5\); \}' % ((word,) * 5),
    r'int32_t ds_dip\(uint8_t \*%s, uint16_t %s\) \{ return core_dip\(\(void \*\)\1, \2\); \}' % ((word,) * 2)]
sys.exit(len(lines) != len(rule) or not all(re.fullmatch(a, b) for a, b in zip(rule, lines)) or len(set(lines)) != len(lines))
END

# 3. The same shuttle.lsr becomes the library. `--allow none` refuses C, assembly and devices in it, `ships no memory` a heap.
sh build.sh "$work/shuttle.dylib" || refuse 'it does not build'

# 4. The finished library: three functions, nothing from others but what a stop needs, no words that change, no trap.
nm -gUj "$work/shuttle.dylib" > "$work/gives"
[ "$(sort "$work/gives" | tr '\n' ' ')" = '_ds_dip _ds_pull _ds_set ' ] || refuse 'it exports something else'
nm -uj "$work/shuttle.dylib" > "$work/takes"
if grep -vxE '___stderrp|_abort|_fprintf|_fputc' "$work/takes"; then refuse 'it calls something else'; fi
otool -l "$work/shuttle.dylib" > "$work/loads"
grep -q 'segname __TEXT$' "$work/loads" || refuse 'nobody can read its segments'
if grep -E 'segname __(DATA|BSS|COMMON|DATA_DIRTY)$' "$work/loads"; then refuse 'it has words that change'; fi
otool -tv "$work/shuttle.dylib" > "$work/code"
grep -q '^_ds_pull:$' "$work/code" || refuse 'nobody can read its code'
if grep -wE 'brk|udf|hlt|svc|hvc|smc' "$work/code"; then refuse 'it has an instruction that traps'; fi

mv "$work/shuttle.dylib" shuttle.dylib
echo 'Shown for every allowed call: all accesses stay in bounds, nothing stops, and every call ends. Built shuttle.dylib.'
