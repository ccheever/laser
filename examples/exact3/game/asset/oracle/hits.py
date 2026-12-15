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
        return m[0]+'\n    __atomic_add_fetch(&asset_calls[%d], 1, __ATOMIC_RELAXED);'%functions.index(m[1])
    # Static counters require no allocations on the path under measurement.
    # Write once on process exit, after the allocation assertions.
    prefix = '#include <stddef.h>\n#include <stdint.h>\n#include <string.h>\nstatic uint64_t asset_calls[%d];\n'%len(functions)
    names = ',\n'.join(f'    "{name}"' for name in functions)
    suffix = f'''
#include <stdio.h>
#include <stdlib.h>
static const char *const asset_names[{len(functions)}] = {{
{names}
}};
uint64_t ga_hits_for(const char *name) {{
    for (size_t i = 0; i < {len(functions)}; ++i) {{
        if (strcmp(asset_names[i], name) == 0) {{
            return __atomic_load_n(&asset_calls[i], __ATOMIC_RELAXED);
        }}
    }}
    abort();
}}
static void __attribute__((destructor)) asset_report(void) {{
    const char *path = getenv("GA_HITS");
    if (!path || !path[0]) return;
    FILE *f = fopen(path, "a");
    if (!f) abort();
'''
    for i,name in enumerate(functions):
        suffix += f'    if (__atomic_load_n(&asset_calls[{i}], __ATOMIC_RELAXED)) fputs("{name}\\n", f);\n'
    (d/'instrumented.c').write_text(prefix+re.sub(pattern,enter,source)+suffix+'    fclose(f);\n}\n')
