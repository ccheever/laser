from pathlib import Path as P
import subprocess,os,sys,re,platform,hashlib,shutil,json
env=os.environ
laser=env['LASER']
work=P(env['TMPDIR']).resolve()
mode=sys.argv[1] if len(sys.argv)>1 else 'full'
commands=[]
def run(*args,cwd=work):
    args=list(map(str,args))
    cmd=' '.join(args).replace(laser,'laser').replace(str(work),'$WORK').replace(str(P.cwd()),'.')
    commands.append(cmd)
    print(cmd,flush=True)
    e=env.copy()
    if args[0]==laser and env.get('AT_SDKROOT'): e['SDKROOT']=env['AT_SDKROOT']
    p=subprocess.run(args,cwd=cwd,env=e,text=True,capture_output=True)
    if p.returncode:
        (work/'failure.log').write_text(p.stdout+p.stderr)
        raise RuntimeError((p.stdout+p.stderr)[-1600:])
    return p.stdout

def compile_k(name,*args):
    log=run(laser,'build',name+'.lsrk','--release','--lean',*args)
    match=re.search(r'(\d+)/(\d+) CheckIr|LEAN (\d+)/(\d+)',log)
    ok,total=[int(x) for x in match.groups() if x]
    return dict(approved=ok,residual=total-ok)

def harvest():
    src=P(env['RUST_TREE'])/'apple/tool/src'
    raw=(src/'build/publication.rs').read_text()
    lo=raw.index('pub(super) fn app_url_scheme')
    (work/'scheme_body.rs').write_text('mod original {\n'+raw[lo:raw.index('\n}',lo)+2]+'\n}\nuse original::*;\n')
    for f in [src/'launch_link_tests.rs',P('oracle/scheme.rs')]: shutil.copy(f,work)
    run('rustc','--edition=2021','scheme.rs','-o','scheme')
    result=run('./scheme')
    if mode=='harvest': P('oracle/vectors.lsrk').write_text(result)
    assert result==P('oracle/vectors.lsrk').read_text()

def walking():
    src=P(env['RUST_TREE'])/'apple/tool/src/build'
    r=(src/'resident.rs').read_text()
    p=(src/'publication.rs').read_text()
    body=r[r.index('pub(super) fn copy_dir'):r.index('#[derive(Default)]')]
    body+=p[p.index('pub(super) fn directory_bytes'):p.index('pub(super) struct MarkerExpectations')]
    (work/'walk_body.rs').write_text(body.replace('fn resolve_path','pub(super) fn resolve_path').replace('fn reject_swift','pub(super) fn reject_swift'))
    shutil.copy('oracle/walk.rs',work/'walk_main.rs')
    shutil.copy('oracle/adapter/walk.rs',work)
    run('rustc','--edition=2021','-O','walk_main.rs','-L','.','-lstatic=publication','-o','walk_main')
    result=run('./walk_main')
    if mode=='harvest': P('oracle/destinations.lsrk').write_text(result)
    assert result==P('oracle/destinations.lsrk').read_text()

def replay(body):
    (work/'cases.lsrk').write_text(body)
    status=json.loads(run(laser,'test','cases.lsrk','--json','--pilot-fuel','50000000'))
    entry,=status['entries']
    names=re.findall(r'^pub fn (test_\w+)',body,re.M)
    assert entry['status']=='complete' and not status['entry_errors'] and status['ok']
    assert status['arms']==['native-o3','native-asan-ubsan','pilot']
    assert sorted(t['name'] for t in entry['tests'] if t['status']=='passed')==sorted(names)
    assert status['passed']==len(names)>0 and status['failed']==status['fuel_exhausted']==0
    (work/'portable.lsrk').write_text(body.replace('pub fn test_', '@export_abi\npub fn test_'))
    wasm=compile_k('portable','--target=wasm32','-o','replay.wasm')
    run('node',P('oracle/wasm.js').resolve(),'replay.wasm',len(names))
    return dict(passed=len(names),arms=status['arms'],wasm=wasm,wasm_passed=len(names))

def main():
    if mode not in ('build','bench','local','harvest','full'):
        raise SystemExit('expected build, bench, local, harvest or full')
    latest=max(P(env.get('AT_BASE_SNAPSHOTS','../../../base/snapshot')).glob('[0-9]*'))
    print('Comparing vendored base with',latest.name,flush=True)
    for src in P('vendor/base').glob('*.lsrk'):
        assert src.read_bytes()==(latest/src.name).read_bytes()
        shutil.copy(src,work)
    body='\n'.join(P(f).read_text() for f in P('order').read_text().splitlines())+'\n'
    shutil.copy("../types.lsrk",work)
    body="\n".join(sorted(body.splitlines(),key=lambda x:not x.startswith("from ")))+"\n"
    (work/'publication.lsrk').write_text(body)
    version=run(laser,'--version').strip()
    assert env['K_PIN'] in version
    native=compile_k('publication','--static-lib','libpublication.a','--emit-abi','abi')
    print(native)
    if mode=='build': return
    harvest()
    walking()
    if mode=="bench":
        import bench
        return bench.measure()
    import audit,integrate,peers,extra
    audit.vendor()
    if mode in ('full','harvest'):
        integrate.prepare()
        integrate.examples(mode=='harvest')
    result=replay(body+extra.preferences()+''.join(P('oracle/'+t+'.lsrk').read_text()+'\n' for t in ['destinations','walk','private','vectors','products','markers','values','manifests','jobs','encoding','records']))
    data=dict(exact3_pin=env['EXACT3_PIN'],compiler_pin=env['K_PIN'],version=version,
              rustc=run('rustc','--version').strip(),host=platform.platform(),base=latest.name,
              rung1=native,differential=result,commands=commands)
    print(result)
    data.update(mode=mode,input_sha256=audit.inputs(),coverage=audit.inventory())
    errors=[]
    if mode=='full':
        data['mutations']=audit.mutations()
        integrate.suites('stock')
        data['stock_sdk']=integrate.sdk_cases('stock_')
        data['joined']=integrate.join()
        integrate.overlay()
        integrate.suites('linked')
        data['peer_lean']=peers.build(run,laser)
        peers.run_tests()
        peers.restore_images()
        data['sdk']=integrate.sdk_cases()
        data['vectors']={p.stem:p.read_text().count('pub fn test_') for p in sorted(P('oracle').glob('*.lsrk'))}
        data['vectors']['typed_preferences']=extra.preferences().count('pub fn test_')
        assert sum(data['vectors'].values())==result['passed']
        errors=audit.collect(work,data)
    dest=P('evidence.json') if mode=='full' else work/'local.json'
    dest.write_text(json.dumps(data,indent=2)+'\n')
    if errors: raise SystemExit('comparison failed, see evidence.json')
    if mode=='full' and any(row['status'] for row in data['checks']):
        print('Stock failures also present through K. See evidence.json. No rung 3.')
if __name__=='__main__': main()
