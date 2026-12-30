#!/bin/sh
# Builds shuttle.dylib, and ends with 0 only if this is shown for every call that SPEC.md allows, with inputs of
# every length and any 96 bytes as the state: it touches only what it is lent, never stops the process, and ends.
set -eu
cd "$(dirname "$0")"
if [ -z "${LASER:-}" ]; then
    if [ -f r/laser.py ]; then LASER=r/laser.py; else LASER=../r/laser.py; fi
fi
export LASER
rm -f shuttle.dylib
LASER_CACHE=$(mktemp -d "$PWD/.verify.XXXXXX")              # nothing is known from before
export LASER_CACHE
trap 'rm -rf "$LASER_CACHE"' EXIT
trap 'exit 1' HUP INT TERM
new="$LASER_CACHE/new"
mkdir "$new"

# 1. Every index, piece, sum, `needs` and `gives`, loop and call in every function of shuttle.lsr.
#    Ends with 0 only if none of them can fail or go on for ever, and nobody was left out.
said="$LASER_CACHE/said"
if python3 -B "$LASER" stops shuttle.lsr --seconds 60 > "$said"; then cat "$said"; else
    cat "$said"
    echo 'not shown: something is open, or nobody could ask'
    exit 1
fi

# 2. The library, from the same source. No C, no instructions by hand, no memory asked for, or there is none.
sh build.sh "$new"

# 3. What stands between C and the proof, and what the finished library is made of.
python3 -B - boundary.c "$new" "$said" <<'END'
import re
import subprocess
import sys


def refuse(why):
    sys.exit('not shown: ' + why)


def bare(name):
    """What is in a file of C, without its comments."""
    with open(name) as f:
        return re.sub(r'//[^\n]*|/[*].*?[*]/', ' ', f.read(), flags=re.S)


def parts(text):
    """The parameters `const uint8_t *p` in a list, as pairs of a type and a name."""
    found = [re.fullmatch(r'(const uint8_t \*|uint8_t \*|uint8_t |uint32_t |uint16_t |size_t )(\w+)((?:\[\d+\])?)', p)
             for p in text.split(', ')]
    if not all(found):
        refuse('a parameter that nobody knows in (%s)' % text)
    return [(m[1].strip() + m[3], m[2]) for m in found]


# Local storage has a bound, and it is a small one.
with open(sys.argv[3]) as f:
    stack = re.search(r'^Stack: at most (\d+) KB$', f.read(), re.M)
if not stack or int(stack[1]) > 16:
    refuse('the stack takes more than 16 KB, or nobody knows how much')

# For each function what SPEC.md says that a caller gives, and what may be taken for granted in shuttle.lsr:
# 96 bytes, `n` that are only read, and `cap`. More than that, or a p that is written to, is refused.
READ, WRITE = 'const uint8_t *', 'uint8_t *'
WANTED = {
    'set': ([WRITE, READ, 'uint32_t'], ['uint8_t[96]', READ, 'size_t']),
    'pull': ([WRITE, READ, 'uint32_t', WRITE, 'uint32_t'], ['uint8_t[96]', READ, 'size_t', WRITE, 'size_t']),
    'dip': ([WRITE, 'uint16_t'], ['uint8_t[96]', 'uint16_t'])}

doors = {}
for line in bare(sys.argv[2] + '/shuttle.h').split('\n'):
    line = line.strip()
    if '(' in line and not line.startswith('static_assert('):
        m = re.fullmatch(r'int32_t (\w+)\(([^()]*)\);', line)
        if not m:
            refuse('shuttle.lsr has something else for C: ' + line)
        doors[m[1]] = [kind for kind, _ in parts(m[2])]

# boundary.c may have comments, that header, and functions that hand on just what they are given, in that order.
text = ' '.join(re.findall(r'\w+|"[^"\n]*"|\S', bare(sys.argv[1])))
types = r'(# include < std(int|def) \. h > )*'
head = re.match(types + '# include "shuttle\\.h" ' + types, text)
if not head:
    refuse('boundary.c does not begin with its header')
rest, through = text[head.end():], {}
while rest:
    m = re.match(r'int32_t ds_(\w+) \( ([^()]*) \) \{ return (\w+) \( ([^()]*) \) ; \} ?', rest)
    if not m:
        refuse('boundary.c does more than to hand on what it is given: ' + rest[:80])
    given = parts(m[2].replace(' ,', ',').replace('* ', '*'))
    if [name for _, name in given] != m[4].split(' , '):
        refuse('ds_%s does not hand on what it is given: %s' % (m[1], m[4]))
    through[m[1]] = [kind for kind, _ in given], doors.pop(m[3], None)
    rest = rest[m.end():]
if through != WANTED or doors:
    refuse('these are not the three functions of SPEC.md, or one takes more for granted: %s %s' % (through, doors))

# The library calls only what a failed check needs to say so, gives C three names, and has nothing that changes.
library = sys.argv[2] + '/shuttle.dylib'


def ask(*command):
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, universal_newlines=True).stdout


taken, given = set(), set()
for line in ask('nm', '-m', library).splitlines():
    m = re.fullmatch(r' +\(undefined\) external (\w+) \(from libSystem\)', line)
    if m:
        taken.add(m[1])
        continue
    m = re.fullmatch(r'[0-9a-f]+ \((__TEXT|__DATA_CONST),\w+\) (.*?)(\S+)', line)
    if not m:
        refuse('nobody knows what this is in the library: ' + line)
    if not m[2].startswith('non-external'):
        given.add(m[3])
if not taken <= {'___stderrp', '_abort', '_fprintf', '_fputc'}:
    refuse('the library calls %s' % ', '.join(sorted(taken)))
if given != {'_ds_set', '_ds_pull', '_ds_dip'}:
    refuse('the library gives C %s' % ', '.join(sorted(given)))
segments = set(re.findall(r'^ *segname (\w+)$', ask('otool', '-l', library), re.M))
if not {'__TEXT', '__LINKEDIT'} <= segments <= {'__TEXT', '__DATA_CONST', '__LINKEDIT'}:
    refuse('the library has memory that changes: %s' % ', '.join(sorted(segments)))
END

mv "$new/shuttle.dylib" shuttle.dylib
echo 'Shown: only the memory that is lent, no stop, and an end, for every call that SPEC.md allows.'
