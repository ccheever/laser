"""Record each K function entered by the native clients, including inlined calls."""
import os, re, sys
from pathlib import Path

d = Path(os.environ['S'])
functions = sorted(re.findall(r'^(?:pub )?fn (ga_\w+)\(', (d/'asset.lsrk').read_text(), re.M))
if sys.argv[1]=='check':
    hits = set((d/'hits.log').read_text().split())
    absent = set(functions)-hits
    print(f'Native asset functions entered: {len(functions)-len(absent)}/{len(functions)}')
    if absent:
        raise SystemExit('No integrated call: '+', '.join(sorted(absent)))
    (d/'integrated-functions.txt').write_text('\n'.join(functions)+'\n')
else:
    source=(d/'abi/asset.c').read_text()
    pattern=r'(?m)^(?:static )?uint32_t laser_(ga_\w+)\(.*\) \{$'
    assert sorted(re.findall(pattern,source))==functions
    def enter(m):
        return m[0]+'\n    __atomic_store_n(&asset_seen[%d], 1, __ATOMIC_RELAXED);'%functions.index(m[1])
    # Static flags require no allocations on the path under measurement.
    # Write once on process exit, after the allocation assertions.
    prefix = 'static unsigned char asset_seen[%d];\n'%len(functions)
    suffix = '''
#include <stdio.h>
#include <stdlib.h>
static void __attribute__((destructor)) asset_report(void) {
    const char *path = getenv("GA_HITS");
    if (!path) return;
    FILE *f = fopen(path, "a");
    if (!f) abort();
'''
    for i,name in enumerate(functions):
        suffix += f'    if (__atomic_load_n(&asset_seen[{i}], __ATOMIC_RELAXED)) fputs("{name}\\n", f);\n'
    (d/'instrumented.c').write_text(prefix+re.sub(pattern,enter,source)+suffix+'    fclose(f);\n}\n')
