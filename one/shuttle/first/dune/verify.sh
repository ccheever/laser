#!/bin/sh
# sh verify.sh: builds shuttle.dylib, and ends with 0 only if it is shown for every allowed call, with every
# length and after any other calls, that it keeps to its memory, that nothing stops it, and that it ends.
# NOTES.md says what each step is for.
set -eu
cd "$(dirname "$0")"
laser=${LASER:-r/laser.py}
no() { echo "not shown: $*"; exit 1; }
rm -f shuttle.dylib
[ "$(uname -sm)" = "Darwin arm64" ] || no "this is for macOS on Arm64"
for tool in python3 clang ld nm otool; do command -v "$tool" > /dev/null || no "$tool is missing"; done
[ -f "$laser" ] || no "$laser is missing"
mkdir -p tmp
work=$(mktemp -d "$PWD/tmp/verify.XXXXXX")
trap 'rm -rf "$work"' EXIT
export LASER_CACHE="$work/cache"                        # nothing is known from before

# 1. The prover is asked about each check, loop and call in each function, for all inputs of all lengths.
#    This ends with 1 if one of them is open or got no answer, and with 2 if the file is refused or nobody could ask.
python3 -B "$laser" stops shuttle.lsr --seconds 300

# 2. The release build of the same file, with all its checks. Laser refuses it if anything in there is C, was
#    written in instructions, asks for memory or calls C.
sh build.sh "$work/shuttle.dylib"

# 3. The finished library.
python3 -B - "$work/shuttle.dylib" <<'END'
import re, subprocess, sys

def lines(*command):
    run = subprocess.run(command + (sys.argv[1],), check=True, stdout=subprocess.PIPE, universal_newlines=True)
    return run.stdout.splitlines()

def need(ok, *what):
    if not ok:
        sys.exit('not shown: ' + ' '.join(map(str, what)))

# It gives the three functions, and takes only what a check that fails needs to say so and to stop.
gives, takes = set(), set()
for line in lines('nm', '-m'):
    word = re.sub(r' \(from \w+\)$', '', line).split()
    if '(undefined)' in word:
        takes.add(word[-1])
    elif 'external' in word:
        gives.add(word[-1])
need(gives == {'_ds_set', '_ds_pull', '_ds_dip'}, 'it exports', *sorted(gives))
need(takes <= {'___stderrp', '_abort', '_fprintf', '_fputc'}, 'it takes', *sorted(takes))

# It has no memory of its own that can be written, and nothing that runs when it is loaded.
sections = set(re.findall(r'sectname (\S+)\n\s+segname (\S+)', '\n'.join(lines('otool', '-l'))))
known = {(x, '__TEXT') for x in ('__text', '__stubs', '__const', '__cstring', '__unwind_info', '__eh_frame')}
known |= {(x, '__DATA_CONST') for x in ('__const', '__got')}
need(('__text', '__TEXT') in sections and sections <= known, 'it has the sections', *sorted(sections))

# The boundary in C cuts lengths down to 32 bits, goes on to Laser's function, and does nothing else.
code, name = {}, None
for line in lines('otool', '-tv'):
    word = line.split()
    if re.match(r'_\w+:$', line):
        name = line[:-1]
    elif name and re.match(r'[0-9a-f]{16}$', word[0]):
        code.setdefault(name, []).append(' '.join(word[1:]))
for name, cut in (('set', ['w2']), ('pull', ['w2', 'w4']), ('dip', [])):
    want = ['mov %s, %s' % (w, w) for w in cut] + ['b _door_' + name]
    got = code.get('_ds_' + name, [])
    need(sorted(got) == sorted(want) and got[-1] == want[-1], 'ds_%s in C is' % name, got)
    need('_door_' + name in code, 'there is no door_' + name)

# None of its instructions is a trap or calls the system.
odd = {x for some in code.values() for x in some if x.split()[0] in ('brk', 'udf', 'hlt', 'svc', 'hvc', 'smc', '.long')}
need(not odd, 'there is', *sorted(odd))
END
mv "$work/shuttle.dylib" shuttle.dylib
echo 'Shown for every allowed call: it keeps to its memory, nothing stops it, and it ends. This is shuttle.dylib.'
