"""Replay the committed bytes and private refusal checks in an isolated K copy."""
import os, sys, subprocess, shutil, re
from pathlib import Path

home=Path(os.environ['WEB_ROUTING_HOME'])
w=Path.cwd()/'sample' if 'KMUTATE_ROOT' in os.environ else Path(os.environ['TMPDIR'])/'sample'
w.mkdir(exist_ok=True)
for f in Path('vendor/base').rglob('*.lsrk'):shutil.copy(f,w)
shutil.copy(home.parent/'types.lsrk',w)
shutil.copy(home.parent/'shared/plan_view.lsrk',w)
shutil.copy('vendor/route/routing_route.lsrk',w)
imports={}
lines=[(home.parent/'history/route_moves.lsrk').read_text()]
for f in sorted(Path('.').glob('*.lsrk')):
    for line in f.read_text().splitlines():
        if line.startswith('from '):
            key,names=line.split(' import ')
            imports.setdefault(key,[]).extend(names.split(', '))
        else: lines.append(line)
source=w/'probe.lsrk'
from limits import cursor_cases
private=Path('oracle/private.lsrk').read_text()+cursor_cases()
tests=re.findall(r'pub fn (test_web_\w+)',private)
body='\n'.join(k+' import '+', '.join(v) for k,v in imports.items())+'\n'+'\n'.join(lines)
body+='\n'+private+'\n@export_abi\npub fn web_routing_private() -> u32:\n\tfacets no_gc, fuel\n'
for i,name in enumerate(tests):
    body+=f'\tif not {name}(): return {i+1}\n'
source.write_text(body+'\treturn 0\n')
subprocess.run([os.environ['LASER'],'build',source,'--release','--lean','--target=wasm32','-o',w/'probe.wasm'],check=True)
subprocess.run(['node','oracle/wasm.mjs',w/'probe.wasm','private'],check=True,timeout=30)
