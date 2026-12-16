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
    # R9 per entry: every exported function gets a wrapper that, while
    # ga_poison_set names it, changes all it answers: each word of each
    # slice it may write and its return value. oracle/adapter/dispatch.rs
    # arms one entry at a time and oracle/poison.py requires the entry's
    # result to change.
    exported=re.findall(r'(?m)^uint32_t laser_(ga_\w+)\((.*)\) \{$',source)
    wrappers=[]
    for name,params in exported:
        args=[p.strip().rsplit(' ',1) for p in params.split(',')]
        call=', '.join(a[1].lstrip('*') for a in args)
        harm=[]
        for ty,var in args:
            if var=='*out_ret':
                harm.append({'bool':'*out_ret = !*out_ret;','uint32_t':'*out_ret ^= 1u;','uint64_t':'*out_ret ^= 1u;',
                             'GcRollKey':'out_ret->value ^= 1u;','float':'*out_ret = -*out_ret - 1.0f;'}[ty])
            elif ty.startswith('LaserMutSlice'):
                op='%s.ptr[i] = -%s.ptr[i] - 1.0f;'%(var,var) if ty.endswith('F32') else '%s.ptr[i] ^= 1u;'%var
                harm.append('for (uint32_t i = 0; i < %s.len; ++i) %s'%(var,op))
            else:
                assert ty.startswith('LaserSlice') or ty in ('uint32_t','uint64_t','bool','float','int32_t'),(name,ty)
        assert harm,name
        wrappers.append('uint32_t laser_%s(%s) {\n    uint32_t status = laser_%s__k(%s);\n    if (asset_poison == %d) {\n        %s\n    }\n    return status;\n}\n'
                        %(name,params,name,call,functions.index(name),'\n        '.join(harm)))
    body=re.sub(pattern,enter,source)
    body=re.sub(r'(?m)^uint32_t laser_(ga_\w+)\((.*)\) \{$',r'static uint32_t laser_\1__k(\2) {',body)
    # Static counters require no allocations on the path under measurement.
    # Write once on process exit, after the allocation assertions.
    prefix = '#include <stddef.h>\n#include <stdint.h>\n#include <string.h>\nstatic uint64_t asset_calls[%d];\nstatic int asset_poison = -1;\n'%len(functions)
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
void ga_poison_set(const char *name) {{
    asset_poison = -1;
    if (!name) return;
    for (size_t i = 0; i < {len(functions)}; ++i) {{
        if (strcmp(asset_names[i], name) == 0) {{
            asset_poison = (int)i;
            return;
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
    (d/'instrumented.c').write_text(prefix+body+'\n'+'\n'.join(wrappers)+suffix+'    fclose(f);\n}\n')
