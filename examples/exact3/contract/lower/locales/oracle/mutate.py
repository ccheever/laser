"""Run only the selected module's vector groups and transitive K dependencies."""
import os, re, subprocess, sys, tempfile
from pathlib import Path
from join import library,src
group=sys.argv[1]
spec={'strings':['text','texts','bake','push'],'formats':['record','records'],'direction':['rtl'],'media':['literal','audio','session','metadata'],'frames':['web','frame','cmd'],'live_time':['time'],'projection':['time'],'intersect':['css','margin']}
from subset import subset
body=library()+'\n'+(src/'oracle/replay.lsrk').read_text()
for key,owner in [('direction_limits','direction'),('media_edges','media'),('strings_edges','strings'),('projection_edges','projection'),('format_limits','formats'),('frame_misuse','frames'),('bad_projection','projection'),('margin_refusal','intersect')]:
    if group!=owner: body=body.replace('pub fn test_cl_locales_'+key,'fn cl_unused_'+key)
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
    subprocess.run(['node',src/'oracle/wasm.js',str(len(names))],check=True,timeout=10)
