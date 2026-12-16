"""Join the changed K file with its callers and replay their Rust vectors.

Run in kmutate's copy. Compile just the transitive declarations required
by tests of the selected file, retaining that file's entire implementation.
"""
import os, re, subprocess, sys, tempfile
from pathlib import Path
from join import joined

target=sys.argv[1].removesuffix('.lsrk')+'.lsrk'
modules=Path('modules').read_text().split()
assert target in modules and '/' not in target
unit=joined()
tests='\n'.join(Path('oracle',f).read_text() for f in ('replay.lsrk','transport.lsrk','keychecks.lsrk'))
pattern=r'^(?:@export_abi\n)?(?:pub )?(?:record|fn|const) (\w+).*?(?=^(?:@export_abi|(?:pub )?(?:record|fn|const) )|\Z)'
def declarations(text):
    matches=list(re.finditer(pattern,text,re.M|re.S))
    bodies={m[1]:m[0] for m in matches}
    assert len(bodies)==len(matches), 'duplicate declaration in mutation input'
    return bodies
defs=declarations(unit+'\n'+tests)
local=set(declarations(Path(target).read_text()))
names=set(defs)
uses={name:set(re.findall(r'\b\w+\b',src)) & names for name,src in defs.items()}
def reach(start):
    used=set(start)
    todo=list(start)
    while todo:
        new=uses[todo.pop()]-used
        used.update(new)
        todo.extend(new)
    return used

vectors={}
for path in sorted(Path('oracle').glob('*.hex')):
    name={'cycles':'graphs'}.get(path.stem,path.stem)
    fn='st_'+name
    if fn+'_vectors' in defs: fn+='_vectors'
    assert fn in defs,fn
    if reach([fn]) & local:
        vectors[fn]=bytes.fromhex(path.read_text())
probes=[name for name in defs if name.startswith('test_') and reach([name]) & local]
assert vectors,(target,local)
needed=reach(local | set(vectors) | set(probes))
src='\n'.join(body for name,body in defs.items() if name in needed)
if sys.argv[2:]==['--arms']:
    import json
    # Only surviving changes need a three-arm rerun. Keep the exact same
    # declaration closure, boundary probes and saved vector families.
    expected=set(probes)
    for fn,data in vectors.items():
        expected.add('test_sample_'+fn)
        literal=''.join('\\x%02x'%b for b in data)
        src+=f'\npub fn test_sample_{fn}() -> u32:\n\tfacets no_gc, fuel\n\treturn {fn}(b"{literal}")\n'
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as work:
        path=Path(work,'sample.lsrk').resolve()
        path.write_text(src)
        command=[os.environ['LASER'],'test',str(path),'--pilot-fuel','100000000',
                 '--native-timeout-ms','3600000','--json']
        result=subprocess.run(command,cwd=work,stdout=subprocess.PIPE,timeout=3600)
        report=json.loads(result.stdout)
        entry,=report['entries']
        assert (report['test_report_version']==2 and not report['entry_errors']
                and entry['status']=='complete' and Path(entry['path']).resolve()==path
                and set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
                and not report['fuel_exhausted'])
        assert {t['name'] for t in entry['tests']}==expected
        assert len(expected)==report['passed']+report['failed']
        assert report['ok'] and not result.returncode and not report['failed']
    sys.exit(0)
assert len(sys.argv)==2
src+='\n@export_abi\npub fn sample_checks() -> u32:\n\tfacets no_gc, fuel\n'
for i,name in enumerate(probes):
    condition='not '+name+'()' if '-> bool:' in defs[name].splitlines()[0] else name+'()!=0'
    src+=f'\tif {condition}: return {i+1}\n'
src+='\treturn 0\n'
driver=['#include "abi/sample.h"', '#include <stdio.h>', '#include <stdlib.h>',
        'int main(void) { uint32_t result=0; if(laser_sample_checks(&result) || result) {fprintf(stderr, "boundary check %u\\n", result); return 1;}']
for fn,data in vectors.items():
    src+=f'\n@export_abi\npub fn sample_{fn}(data: Slice[u8]) -> u32:\n\tfacets no_gc, fuel\n\treturn {fn}(data)\n'
    driver.append(f'''{{ uint8_t *bytes=malloc({len(data)});
    if (!bytes || fread(bytes,1,{len(data)},stdin)!={len(data)}) return 2;
    if (laser_sample_{fn}((LaserSliceU8){{bytes,{len(data)}}}, &result) || result) {{
        fprintf(stderr, "{fn} at %u\\n",result); return 1;
    }} free(bytes); }}''')
driver.append('return 0;}')
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as work:
    Path(work,'sample.lsrk').write_text(src)
    Path(work,'sample.c').write_text('\n'.join(driver))
    build=subprocess.run([os.environ['LASER'],'build','sample.lsrk','--dev','--lean','--force-all-checks','--emit-abi','abi','--static-lib','sample.a','--json'],cwd=work,stdout=subprocess.PIPE)
    if build.returncode: sys.exit(build.stdout.decode()[-1000:])
    subprocess.run([os.environ.get('CC','cc'), 'sample.c','sample.a','-lm','-o','runner'],cwd=work,check=True)
    print(target,sorted(vectors),probes,flush=True)
    p=subprocess.run(['./runner'],input=b''.join(vectors.values()),cwd=work,timeout=12)
    sys.exit(p.returncode)
