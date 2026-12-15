"""Count reached function entries in a scratch build of the entire K replay."""
import os
from pathlib import Path
import re
import runpy
import subprocess

work = Path(os.environ['CARGO_TARGET_DIR']) / 'grants-trace'
work.mkdir(parents=True, exist_ok=True)
os.environ['GR_WORK'] = str(work)
runpy.run_path('oracle/build.py')
native = work / 'native'
subprocess.run([os.environ['LASER'], 'build', str(work / 'test.lsrk'),
                '--target=native64', '--release', '--lean', '--emit-abi', str(native)],
               check=True)

def functions(filename):
    source = (work / filename).read_text()
    return set(re.findall(r'(?m)^(?:pub )?fn (\w+)\(', source))

library = functions('grants.lsrk')
all_names = functions('test.lsrk')
tests = sorted(n for n in all_names if n.startswith('test_gr_'))
assert library and tests and library < all_names
seen = []

def mark(match):
    name = match[1]
    if name not in all_names:
        return match[0]
    seen.append(name)
    return match[0] + f'\n    reached[{len(seen)-1}] = 1;'

source = re.sub(r'(?m)^(?:static )?uint32_t laser_(\w+)\(.*?\) \{$',
                mark, (native / 'test.c').read_text())
assert sorted(seen) == sorted(all_names), 'K/C function mismatch'
code = ['#include <stdio.h>', f'static int reached[{len(seen)}];',
        source, 'int main(void) { uint32_t value = 0; int missing = 0;']
for name in tests:
    code.append(f'if (laser_{name}(&value) || value) {{ puts("{name} failed"); return 1; }}')
for i, name in enumerate(seen):
    code.append(f'if (!reached[{i}]) {{ puts("{name} uncalled"); missing++; }}')
code.append('return missing != 0; }')
trace = native / 'trace.c'
trace.write_text('\n'.join(code) + '\n')
subprocess.run(['clang', '-std=c11', '-ffp-contract=off', '-O0', str(trace),
                '-o', str(work / 'trace')], check=True)
subprocess.run([str(work / 'trace')], check=True)
print(f'All {len(library)} library functions reached across {len(tests)} K tests')
