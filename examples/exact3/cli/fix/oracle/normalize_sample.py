"""Build only the reachable K definitions during a single-source fault sweep."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys,tempfile
sys.path.insert(0,'oracle')
import join,normalize

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    w=Path(tmp)
    join.stitch(w,[r for r in join.groups() if r['group'] in ('manual','parse','catalog','fix')])
    source=(w/'joined.lsrk').read_text()
    matches=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)',source,re.M))
    defs={m[1]:source[m.start():matches[i+1].start() if i+1<len(matches) else len(source)]
          for i,m in enumerate(matches)}
    queue={'xcli_fix_normalize','xcli_fix_decode'}
    used=set()
    while queue:
        key=queue.pop()
        used.add(key)
        queue|=(set(re.findall(r'\w+',defs[key]))&defs.keys())-used
    body='\n'.join(s for name,s in defs.items() if name in used)
    active=set(re.findall(r'\w+',body))
    for name,symbols in re.findall(r'^from "(.*?)" import (.+)',source,re.M):
        names=[s for s in symbols.split(', ') if s in active]
        if names:body='from "'+name+'" import '+', '.join(names)+'\n'+body
    (w/'manual.lsrk').write_text(body+'\n')
    oracle=Path('fix/oracle')
    normalize.wasm(oracle,w)
    shutil.copy(oracle/'normalize.mjs',w)
    args=[os.environ['LASER'],'build','manual.lsrk','--release','--lean','--target=wasm32','--json',
          '--wasm-export','laser_xcli_fix_normalize','--wasm-export','laser_xcli_fix_decode']
    info=json.loads(subprocess.run(args,cwd=w,stdout=subprocess.PIPE).stdout)
    assert info['ok'] and info['verification_mode']=='lean4',info
    subprocess.run(['node','normalize.mjs','sample'],cwd=w,check=True)
