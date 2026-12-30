#!/bin/sh
set -eu
cd "$(dirname "$0")"
build=$(mktemp -d "$PWD/.verify.XXXXXX")
trap 'rm -rf "$build"' EXIT
# Compile the actual release object once, with the lints active.
clippy-driver --edition=2024 --crate-type=lib --emit=obj \
    -D warnings -F clippy::panic -F clippy::unwrap_used -F clippy::expect_used \
    -F clippy::indexing_slicing -F clippy::arithmetic_side_effects \
    -C opt-level=z -C overflow-checks=yes -C panic=abort \
    -C no-vectorize-loops -C no-vectorize-slp rises.rs -o "$build/rises.o"
clang -dynamiclib -Wl,-install_name,@rpath/rises.dylib "$build/rises.o" -o "$build/rises.dylib"
nm "$build/rises.dylib" > "$build/symbols"
otool -tv "$build/rises.dylib" > "$build/text"
/usr/bin/python3 -I - "$build" <<'PY'
"""Small abstract interpreter for single-pass Arm64 leaf functions."""
from graphlib import TopologicalSorter
import re
import sys
from pathlib import Path

def require(ok, why):
    if not ok:
        sys.exit('unproved: ' + str(why))

root = Path(sys.argv[1])
symbol = re.fullmatch(r'([0-9a-f]+) T _rises', (root/'symbols').read_text().strip())
require(symbol, 'unexpected symbols')
entry = int(symbol[1], 16)
lines = (root/'text').read_text().splitlines()
require(lines[1:3] == ['(__TEXT,__text) section', '_rises:'], 'text layout')
code = {}
for j, line in enumerate(lines[3:]):
    pc, instruction = line.split(None, 1)
    require(int(pc, 16) == entry + j*4, 'missing instruction')
    code[int(pc, 16)] = ' '.join(instruction.split())

# w1 is the original length. Identify a fresh 64-bit remaining count
# initialized by a zero-extending copy. No other writers except decrement.
copies = [m[1] for ins in code.values()
          if (m := re.fullmatch(r'mov w(\d+), w1', ins))]
require(len(copies) == 1 and 2 <= int(copies[0]) <= 17, 'counter')
rank = copies[0]
def scratch(reg):
    return 2 <= int(reg) <= 17 and reg != rank

# State is (pc, counter initialized, remaining known positive,
#           byte loaded since last decrement, x0 still a cursor).
todo = [(entry, False, False, False, True)]
seen = set()
without_decrements = TopologicalSorter()
while todo:
    state = todo.pop()
    if state in seen:
        continue
    seen.add(state)
    pc, ready, positive, loaded, cursor = state
    require(pc in code, 'control left function')
    ins = code[pc]
    if ins == 'ret':
        continue
    if ins == 'mov w' + rank + ', w1':
        require(not ready, ins)
        ready = True
    elif ins == 'sub x%s, x%s, #0x1' % (rank, rank):
        require(ready and positive and loaded, ins)
        positive = loaded = False
    elif (m := re.fullmatch(r'(cbz|cbnz) ([wx]\d+), 0x([0-9a-f]+)', ins)):
        require(m[2] == ('x'+rank if ready else 'w1'), ins)
        target = int(m[3], 16)
        without_decrements.add(target, pc)
        todo.append((target, ready, m[1]=='cbnz', loaded, cursor))
        positive = m[1]=='cbz'
    elif (m := re.fullmatch(r'ldrb w(\d+), \[x0\], #0x1', ins)):
        require(cursor and positive and not loaded and scratch(m[1]), ins)
        loaded = True
    elif re.fullmatch(r'cmp [wx]\d+, [wx]\d+', ins):
        pass
    elif (m := re.fullmatch(r'(?:mov|orr|and|eor|cinc|add|sub) [wx](\d+), [a-z0-9#, ]+', ins)):
        require(scratch(m[1]) or m[1] == '0', ins)
        if m[1] == '0':
            cursor = False
    else:
        sys.exit('unproved instruction: ' + ins)
    if ins != 'sub x%s, x%s, #0x1' % (rank, rank):
        without_decrements.add(pc+4, pc)
    todo.append((pc+4, ready, positive, loaded, cursor))

require(set(code) == {s[0] for s in seen}, 'unvisited code')
# A cycle in the remaining graph raises CycleError. Hence every
# cycle consumes a byte, and that requires positive remaining length.
without_decrements.prepare()
print('Verified bounded reads, no traps or calls, decreasing loops.')
PY
mv "$build/rises.dylib" rises.dylib
