"""Reproduce the isolated boundaries. Run after the normal check."""
import os,subprocess,json,sys
from pathlib import Path
root=Path(__file__).resolve().parent.parent
os.chdir(root)
work=Path(os.environ['CARGO_TARGET_DIR'])/'engine-origin'/'repro'
work.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(work)
def call(cmd,cwd=work):
    p=subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    return p.returncode,p.stdout
def build(name,text):
    (work/(name+'.lsrk')).write_text(text)
    status,log=call([os.environ['LASER'],'build',name+'.lsrk','--release','--lean','--emit-abi',name,'--static-lib','lib'+name+'.a'])
    (work/(name+'.log')).write_text(log)
    return status,log
for name in ('lib','hook','links','served','plan','arena','paged'):
    data=Path('repro',name+'.lsrk').read_text()
    if name=='paged':
        import runpy
        os.chdir('vendor/engine/core-fetch')
        data=runpy.run_path('oracle/join.py')['joined']()+'\n'+data
        os.chdir(root)
    status,log=build(name,data)
    print(name,status,log.splitlines()[0])
    if name=='arena' and not status:
        print([l for l in (work/'arena/arena.rs').read_text().splitlines() if 'eo_view' in l])
    if name=='links' and not status:
        os.environ['EO_CONST_ABI']=str(work/'links/links.rs')
        rc,log=call(['rustc','--edition=2021','repro/links.rs','--emit=metadata','-o',work/'links.rmeta'],root)
        print('const use',rc,log.splitlines()[0])
    if name!='paged' or status:continue
    tree=Path(os.environ.get('RUST_TREE') or os.environ['EXACT3_BASE'])
    rc,artifacts=call(['cargo','build','--offline','--locked','-p','exact-engine-origin','--message-format=json'],tree)
    assert not rc,artifacts[-1200:]
    records=[json.loads(l) for l in artifacts.splitlines() if l.startswith('{')]
    records=[r for r in records if r['reason']=='compiler-artifact']
    dirs=sorted({str(Path(f).parent) for r in records for f in r['filenames']})
    fetch=next(f for r in records if r['target']['name']=='exact_core_fetch' for f in r['filenames'] if f.endswith('.rlib'))
    os.environ['EO_URL_ABI']=str(work/'paged/paged.rs')
    rc,log=call(['rustc','--edition=2021',root/'repro/paged.rs',*['-Ldependency='+d for d in dirs],
                 '--extern','exact_core_fetch='+fetch,'-L','native=.','-lstatic=paged','-o','url'])
    assert not rc,log[-1500:]
    rc,log=call([work/'url'])
    print('URL',rc,log[:500])
