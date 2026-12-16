from pathlib import Path
import os,shutil,sys,json,subprocess,re
work=Path(os.environ['TMPDIR'])/'view'
work.mkdir(parents=True,exist_ok=True)
laser=os.environ['LASER']
mode=sys.argv[1]
commands=[]
def run(args,negative=False):
    p=subprocess.run(args,cwd=work,text=True,capture_output=True)
    commands.append(dict(command=" ".join(args).replace(laser,"$LASER"),exit=p.returncode))
    if bool(p.returncode)!=negative:
        print(p.stdout[-1500:],p.stderr[-1500:])
        raise RuntimeError(args)
    return p.stdout+p.stderr
for name in ['../shared.lsrk','../shared/gm_callbacks.lsrk','../native/native_host.lsrk','../native/native_present.lsrk','gm_surfaces.lsrk','gm_view.lsrk']:
    shutil.copyfile(name,work/Path(name).name)
def observe():
    s=(Path(os.environ['RUST_TREE'])/'gpu/metal/src/surface.rs').read_text()
    apply=s[s.index("    fn apply(&self"):s.index("pub(super) fn configure_view_layer")]
    view=s[s.index('        layer_change(\n            "configure view'):s.index('    });\n    ffi::native("release layer"')]
    raw=s[s.index('    layer_change(\n        "attach layer"'):s.index('impl MetalDevice {')]
    (work/'writes.rs').write_text('impl Settings {\n'+apply+"""
fn configure(layer:&CAMetalLayer,view:bool) {
    let settings=Settings{format:2,colorspace:None,framebuffer_only:false,timeout:true};
    let before=settings.clone();
    let device=&1u32;
    let previous_device=Some(Box::new(2u32));
    let count=2;
    let config=Config{width:12,height:16};
    let extent=CGSize;
    let previous=previous_device.clone();
    if view {"""+view+"} else {"+raw+"}")
    shutil.copyfile('oracle/view.rs',work/'view.rs')
    run(['rustc','--edition=2024','-O','view.rs'])
    return run(['./view'])
def test(negative=False):
    r=json.loads(run([laser,'test','selectors.lsrk','--json'],negative))
    assert [e['status'] for e in r['entries']]==['complete']
    assert r['ok']!=negative and bool(r['failed'])==negative
    assert set(r['arms'])=={'pilot','native-o3','native-asan-ubsan'}
    return r
saved=Path('oracle/selectors')
if mode!='view-replay':
    result=observe()
    if mode=='view-record': saved.write_text(result)
    assert saved.read_text()==result
cases=Path('oracle/view.lsrk').read_text()
rows=saved.read_text().splitlines()
for i,e in enumerate(rows):
    cases+=f'\npub fn test_gm_view_{i}() -> bool:\n\tfacets fuel\n\treturn {e}\n'
(work/'selectors.lsrk').write_text(cases)
r=test()
print('selectors',r['passed'],flush=True)
if mode.startswith('view-'): sys.exit()
out=run([laser,'build','gm_view.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libview.a'])
approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',out).groups())
faults={}
module=work/'gm_view.lsrk'
base=module.read_text()
for old,new in [('return 3\n\n@export','return 4\n\n@export'),('view or format','view and format'),('batch.len<6','batch.len<=6'),('1639+i','1638+i'),('if window:', 'if not window:'),('w==width','w!=width'),('raw and not enabled','raw or not enabled'),('if held:','if not held:'),('if not upgraded','if upgraded'),('not preexisting','preexisting')]:
    assert base.count(old)==1,old
    try:
        module.write_text(base.replace(old,new))
        faults[old+' -> '+new]=test(True)['failed']
    finally: module.write_text(base)
report=json.loads(Path('evidence.json').read_text())
report['commands'].extend(commands)
report['rung1']['view_graph']=dict(approved=approved,residual=total-approved)
report['rung2']['vectors']['selectors']=len(rows)
report['rung2']['passed']+=r['passed']
report['rung2']['refused'].update(faults)
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
