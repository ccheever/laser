"""Build only the reachable K definitions during a single-source fault sweep."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys,tempfile
sys.path.insert(0,'oracle')
import join

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    w=Path(tmp)
    join.stitch(w,[r for r in join.groups() if r['group'] in ('manual','parse','catalog','fix','process')])
    source=(w/'joined.lsrk').read_text()
    if os.environ.get('KMUTATE_ROOT'):
        for path in (Path('process/fields.lsrk'),Path('process/render.lsrk')):
            altered=Path(os.environ['KMUTATE_ROOT']).resolve()/path
            original=path.read_text().rstrip()
            assert source.count(original)==1
            source=source.replace(original,altered.read_text().rstrip())
    matches=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)',source,re.M))
    defs={m[1]:source[m.start():matches[i+1].start() if i+1<len(matches) else len(source)]
          for i,m in enumerate(matches)}
    queue={'xcli_render','xcli_render_field'}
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
    oracle=Path('process/oracle')
    shutil.copy(oracle/'render.bin',w)
    shutil.copy(oracle/'wasm.mjs',w)
    args=[os.environ['LASER'],'build','manual.lsrk','--release','--lean','--target=wasm32','--json',
          '--wasm-export','laser_xcli_render','--wasm-export','laser_xcli_render_field']
    info=json.loads(subprocess.run(args,cwd=w,stdout=subprocess.PIPE).stdout)
    assert info['ok'] and info['verification_mode']=='lean4',info
    subprocess.run(['node','wasm.mjs','sample'],cwd=w,check=True)
