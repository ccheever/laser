"""Reproduce the isolated boundaries. Run after the normal check."""
import os,subprocess,json,re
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
# Check the dependency snapshot as well as the isolated miss. A probe
# written for a missing entry must be revised when that entry lands.
definitions=set()
for source in Path('vendor').rglob('*.lsrk'):
    definitions.update(re.findall(r'^(?:pub )?fn (\w+)\(',source.read_text(),re.M))
for fn in ('plan_codec_header','plan_collection_plan_encode','plan_collection_plan_decode'):
    assert fn in definitions,fn
    print(fn,'available. See check.sh plan for the replay.')
for name in ('lib','hook','links','served','arena','page_rows','paged'):
    data=Path('repro',name+'.lsrk').read_text()
    if name=='lib':
        assert {'ce_new_origin','ce_apply_origin_writes'}<=definitions
        print('CoreEngine origin policy available. Probing a live rollback operation.')
    if name=='served':
        requested=re.search(r'return (\w+)\(',data)[1]
        print(requested,'declared in vendor',requested in definitions)
    if name=='paged':
        import runpy
        os.chdir('vendor/engine/core-fetch')
        data=runpy.run_path('oracle/join.py')['joined']()+'\n'+(root/'url.lsrk').read_text()+'\n'+data
        os.chdir(root)
    status,log=build(name,data)
    print(name,status,log.splitlines()[0])
    if name in ('arena','page_rows') and not status:
        fn='eo_view' if name=='arena' else 'eo_page_row'
        print([l for l in (work/name/(name+'.rs')).read_text().splitlines() if fn in l])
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
    print('URL',rc,log)
    if rc: raise SystemExit(rc)
