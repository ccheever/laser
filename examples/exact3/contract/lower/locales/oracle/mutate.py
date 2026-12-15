"""Run only the selected module's vector groups and transitive K dependencies."""
import os, re, subprocess, sys, tempfile
from pathlib import Path
from join import library,src
group=sys.argv[1]
spec={'frames':['web','frame','cmd'],'live_time':['time'],'projection':['time'],'intersect':['css','margin']}
def subset(source):
    chunks=re.split(r'(?=^(?:@export_abi\n)?(?:pub )?(?:fn|record|const) )',source,flags=re.M)
    defs={}
    for chunk in chunks:
        match=re.search(r'^(?:pub )?(?:fn|record|const) (\w+)',chunk,re.M)
        if match: defs[match[1]]=chunk.replace('@export_abi\n','')
    wanted={name for name in defs if name.startswith('test_cl_')}
    pending=list(wanted)
    while pending:
        for dep in set(re.findall(r'\b\w+\b',defs[pending.pop()])) & defs.keys() - wanted:
            pending.append(dep)
            wanted.add(dep)
    return '\n'.join(('@export_abi\n' if k.startswith('test_cl_') else '')+v for k,v in defs.items() if k in wanted)

body=library()+'\n'+(src/'oracle/replay.lsrk').read_text()
cases=[]
for line in (src/'oracle/vectors.tsv').read_text().splitlines():
    tag,expr=line.split('\t')
    if tag in spec[group]: cases.append(expr)
assert cases
for i in range(0,len(cases),12):
    body+=f'\npub fn test_cl_locales_batch_{i}() -> bool:\n  facets no_gc, fuel\n'
    for expr in cases[i:i+12]: body+='  if not ('+expr+'): return false\n'
    body+='  return true\n'
source=subset(body)
names=re.findall(r'^pub fn (test_cl_\w+)\(',source,re.M)
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    os.chdir(d)
    Path('suite.lsrk').write_text(source)
    subprocess.run([os.environ['LASER'],'build','suite.lsrk','--target=wasm32','--release','--lean',
                    *[x for name in names for x in ('--wasm-export','laser_'+name)]],check=True)
    subprocess.run(['node',src/'oracle/wasm.js',str(len(names))],check=True)
