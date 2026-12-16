import os,json,subprocess
from pathlib import Path
group=Path(os.environ['group'])
def run(args,**kw):
    return subprocess.run(args,check=True,**kw)
with open('artifacts.json','w') as f:
    run(['cargo','build','--offline','--locked','--release','-p','contract-syntax','--message-format=json'],cwd=os.environ['RUST_TREE'],stdout=f)
libs=[Path(f) for l in open('artifacts.json') for f in json.loads(l).get('filenames',[]) if f.endswith('.rlib')]
syntax,=[p for p in libs if p.name.startswith('libcontract_syntax')]
def driver(name,extra=()):
    run(['rustc','--edition','2024','-O' if name in ('bench','generated') else '-Copt-level=0','-C','panic=abort',str(group/'oracle'/f'{name}.rs'),*[f'-Ldependency={d}' for d in {p.parent for p in libs}], '--extern',f'contract_syntax={syntax}',*extra,'-o',name])
driver('names')
with open('names.txt','w') as f: run(['./names'],stdout=f)
if os.environ.get('mode')=='bench':
    driver('bench',['--extern','inline_ffi=libinline_ffi.rlib','-L','.'])
run(['python3',str(group/'oracle/adapter/codec.py')])
run(['python3',str(group/'oracle/private.py')])
if os.environ.get('mode')!='bench':
    driver('generated',['--extern','inline_ffi=libinline_ffi.rlib','-L','.'])
    with open('generated.count','w') as f:run(['./generated'],stdout=f)
driver('driver',['--extern','inline_ffi=libinline_ffi.rlib','-L','.'])
with open('answers','w') as f: run(['./driver'],stdout=f)
