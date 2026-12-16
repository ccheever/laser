import shutil, argparse, hashlib, json, os, platform, re, struct, subprocess, sys, tempfile
from pathlib import Path
from overlay import routes, attempt, geometry, private, work, game, log, capture, root
from join import joined, right_tie
from vectors import rows, canonical, align, verify_stream
env=os.environ
laser=env['LASER']
parser=argparse.ArgumentParser()
parser.add_argument('mode',nargs='?',default='check')
parser.add_argument('--evidence','--output',type=Path,default=env.get('EVIDENCE_PATH') or env.get('EVIDENCE_JSON') or env.get('EVIDENCE') or work/'evidence.json')
options=parser.parse_args()
mode=options.mode
destination=Path(env.get('PS_CALLER_DIR',os.getcwd()))/options.evidence
os.chdir(root.parent)
def write_evidence():
    destination.parent.mkdir(parents=True,exist_ok=True)
    destination.write_text(json.dumps(evidence,indent=2)+'\n')
    print('evidence written to',destination,flush=True)
work.mkdir(exist_ok=True,parents=True)
env['TMPDIR']=str(work)
env['PS_LOG']=str(log)
if platform.system()=='Darwin':
    linker=work/'native_ld'/'ld64.lld'
    linker.parent.mkdir(exist_ok=True)
    if not linker.exists(): linker.symlink_to(subprocess.check_output(['xcrun','-f','ld'],text=True).strip())
    env['PATH']=str(linker.parent)+os.pathsep+env['PATH']
evidence=dict(host=platform.platform(),compiler=env['K_PIN'],rust=env['EXACT3_PIN'],commands=[])
def run(*args,cwd=work,reject=False,label=None):
    args=list(map(str,args))
    cmd=' '.join(args).replace(laser,'$LASER').replace(str(root),'oracle').replace(str(work),'$WORK')
    print(cmd,flush=True)
    p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    s=p.stdout
    entry=dict(command=cmd,exit=p.returncode)
    evidence['commands'].append(entry)
    if label:
        (work/(label+'.log')).write_text(s)
        entry['suite']=label
    if args[:2]==['cargo','test']:
        entry['failed']=sum(map(int,re.findall(r'(\d+) failed;',s)))
        entry['passed']=sum(map(int,re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed',s)))
        entry['ignored']=sum(map(int,re.findall(r'(\d+) ignored;',s)))
        print('passed',entry['passed'],'ignored',entry['ignored'],flush=True)
        assert entry['passed'] or p.returncode
    if args[:2]==[laser,'test']:
        try: result=json.loads(s)
        except ValueError: raise RuntimeError(s[-3000:])
        entries=result['entries']
        if result['entry_errors'] or result['fuel_exhausted'] or len(entries)!=1 or entries[0]['path']!=args[2] or entries[0]['status']!='complete':
            raise RuntimeError('incomplete K test run '+s[:1600])
        if reject=='first' and result['ok'] and p.returncode==0 and result['passed'] and not result['failed']:
            return result
        if reject:
            if p.returncode!=1 or result['ok'] or not result['failures']:
                raise RuntimeError('undetected or invalid mutation '+s[:800])
            entry['refused_by']=[e['test'] for e in result['failures'][:3]]
        elif p.returncode or not result['ok'] or result['failed'] or not result['passed']:
            raise RuntimeError('K test failed '+s[:1600])
        return result
    elif p.returncode and not label: raise RuntimeError(s[-4500:])
    return s.strip()
def cargo(*args):
    return run('cargo','test','--locked','--offline',*args,cwd=game)
def harvest():
    for path in work.glob('zero-exact-game-physics-?d.bin'): path.unlink()
    capture()
    tiers=['-p','exact-game-physics-2d','-p','exact-game-physics-3d']
    cargo(*tiers,'--test','source_ground','--','--include-ignored','--test-threads=2')
    cargo(*tiers,'--lib','--','harvest::boundaries','sources::mutations::','sources::port_defaults','--test-threads=2')
    evidence['kernel_tests']=evidence['hook_tests']=0
    for dim in (2,3):
        raw=(work/f'defaults{dim}.lsrk').read_text()
        kernel,hooks=raw.split('pub fn test_ps_hooks_',1)
        assert kernel==(root/f'extra/kernel{dim}.lsrk').read_text()
        assert 'pub fn test_ps_hooks_'+hooks==(root/f'extra/hooks{dim}.lsrk').read_text()
        evidence['kernel_tests']+=kernel.count('pub fn test_')
        evidence['hook_tests']+=raw.count('pub fn test_ps_hooks_')
    attempt()
    run('cargo','run','--profile','test','--offline','--locked','-p','exact-game-physics-3d','--example','attempt',cwd=game)
    private()
    geometry()
    routes()
    cargo('-p','exact-game-physics-sources','--lib')
    for name in ['geometry','private','saved','attempt']:
        path=name+'.lsrk'
        generated=(work/path).read_bytes()
        assert generated and generated==(root/path).read_bytes(), path
        evidence[name+'_tests']=generated.count(b'pub fn test_')
    assert (work/'routes.lsrk').read_bytes()==(root/'extra/routes.lsrk').read_bytes()
    evidence['route_tests']=(work/'routes.lsrk').read_bytes().count(b'pub fn test_')
    observations=[(work/f'zero-exact-game-physics-{tier}d.bin').read_bytes() for tier in (2,3)]
    verify_stream(*observations)
    (work/'zero.bin').write_bytes(observations[0])
    evidence['rust_zero_sha256']=[hashlib.sha256(d).hexdigest() for d in observations]
    return b''.join(sorted(set(canonical(row) for path in log.iterdir() for row in rows(path.read_bytes()))))
def suite(data,edge):
    cases=list(rows(data))
    txt=(root/'replay.lsrk').read_text()
    literal=''.join('\\x%02x'%b for b in edge)
    txt+=f'\npub fn test_ps_zero_words() -> bool:\n\treturn ps_replay(b"{literal}")\n'
    evidence['zero_vectors']=len(list(rows(edge)))
    evidence['zero_sha256']=hashlib.sha256(edge).hexdigest()
    for i in range(0,len(cases),64):
        literal=''.join('\\x%02x'%b for b in b''.join(cases[i:i+64]))
        txt+=f'\npub fn test_ps_batch_{i}() -> bool:\n\treturn ps_replay(b"{literal}")\n'
    return txt+'\n'+(root/'state.lsrk').read_text()+(root/'private.lsrk').read_text()+(root/'transaction.lsrk').read_text()+(root/'selection.lsrk').read_text()+(root/'geometry.lsrk').read_text()+(root/'terrain.lsrk').read_text()+(root/'saved.lsrk').read_text()+(root/'attempt.lsrk').read_text()+''.join(p.read_text() for p in sorted((root/'extra').glob('*.lsrk')))
def rows_module(directory):
    module=Path('rows.lsrk')
    shutil.copyfile(module,Path(directory)/module)
    evidence['rows_sha256']=hashlib.sha256(module.read_bytes()).hexdigest()

def build(src):
    rows_module(work)
    (work/'ps.lsrk').write_text(src)
    v=json.loads(run(laser,'verify','ps.lsrk','--lean','--json'))
    assert v['lean_certify_ok'] and v['ok']
    evidence['lean']=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'])
    run(laser,'build','ps.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libps.a')
    run(laser,'build','ps.lsrk','--release','--lean','--target=wasm32','-o','ps.wasm')
def main():
    src=joined()
    if mode=='bench':
        from bench import bench
        build(src)
        bench(run)
        return
    if mode!='replay':
        from sweep import verify
        evidence['sweeps']=verify()
        snapshots=root.parents[3]/'base/snapshot'
        latest=max(p for p in snapshots.iterdir() if p.is_dir() and p.name.isnumeric())
        # The only base artifact here is the shared math license.
        for path in sorted(Path('vendor').rglob('*')):
            if not path.is_file(): continue
            if path.name=='libm-LICENSE.txt':
                assert path.read_bytes()==(latest/'libm'/path.name).read_bytes(),path
                print(path,'matches base snapshot',latest.name)
                evidence['base_snapshot']=latest.name
            else:
                assert path.read_bytes()==(root.parents[2]/path.relative_to('vendor')).read_bytes(),path
    vectors=root/'windows.bin'
    if mode=='harvest':
        (work/'windows.bin').write_bytes(harvest())
        return
    data=vectors.read_bytes()
    right=right_tie()
    evidence['right_tie']=right
    archive=(root/'zero.bin').read_bytes()
    assert align(archive,False)==archive
    edge=align(archive,right)
    if mode in ('check','strict','differential'):
        evidence['rustc']=run('rustc','--version')
        fresh=harvest()
        verify_stream(fresh,data)
        actual=(work/'zero.bin').read_bytes()
        evidence['host_zero_rows']=verify_stream(actual,edge)
        run('rustc','--edition','2021','-O',root/'tie_probe.rs','-o','tie_probe')
        standalone=[list(map(int,line.split())) for line in run('./tie_probe').splitlines()]
        reference=[list(struct.unpack_from('<6I',row,60)[::3]) for row in list(rows(actual))[:4]]
        assert len(standalone)==len(reference)==4
        evidence['zero_probe']=dict(optimized=standalone,consumer=reference,agree=standalone==reference)

        edge=b''.join(canonical(row) for row in rows(actual))
    tests=suite(data,edge)
    evidence['window_vectors']=len(list(rows(data)))
    print(evidence['window_vectors'],'window vectors')
    if mode=='replay':
        with tempfile.TemporaryDirectory(dir=work) as d:
            Path(d,'suite.lsrk').write_text(src+tests)
            rows_module(d)
            print(run(laser,'test','suite.lsrk','--json',cwd=d)['passed'],'passed')
        return
    evidence.update(k_sha256=hashlib.sha256(src.encode()).hexdigest(),vectors_sha256=hashlib.sha256(data).hexdigest())
    build(src)
    (work/'suite.lsrk').write_text(src+tests)
    result=run(laser,'test','suite.lsrk','--json')
    ok,total=result['passed'],len(result['entries'][0]['tests'])
    print(ok,'passed',result['arms'],flush=True)
    assert ok==total==tests.count('pub fn test_') and ok
    evidence['three_arm_tests']=ok
    evidence['wasm_rows']=int(run('node',root/'wasm.js',vectors))
    assert evidence['wasm_rows']==evidence['window_vectors']
    (work/'target-zero.bin').write_bytes(edge)
    assert int(run('node',root/'wasm.js','target-zero.bin'))==evidence['zero_vectors']
    # Replay both settings in every complete check, with exactly the same
    # production K bodies. Only the target data bit and tie observations vary.
    other=align(archive,not right)
    alt=joined(not right)
    (work/'opposite.lsrk').write_text(alt+(root/'replay.lsrk').read_text()+
        (root/'extra/window_edges.lsrk').read_text()+
        '\npub fn test_ps_other_tie() -> bool:\n\treturn ps_replay(b"'+
        ''.join('\\x%02x'%b for b in other)+'")\n')
    opposite=run(laser,'test','opposite.lsrk','--json')
    assert opposite['passed']==len(opposite['entries'][0]['tests'])
    evidence['opposite_tie_tests']=opposite['passed']
    evidence['opposite_rows']=len(list(rows(other)))
    evidence['opposite_sha256']=hashlib.sha256(alt.encode()).hexdigest()
    # The exact audit edit matters on minNum targets. On a right-tie
    # target its equal branch already returns b, so run this fault on
    # the minNum instantiation as well as the host NaN propagation edits.
    rule='pub fn gm_min(a, b: f32) -> f32:\n\tif a==b:'
    arm=joined(False)
    assert arm.count(rule)==1
    w9=arm.replace(rule,rule.replace('a==b:', 'a==b or a!=a:'))
    (work/'w9.lsrk').write_text(w9+(root/'extra/window_edges.lsrk').read_text())
    fault=run(laser,'test','w9.lsrk','--json',reject=True)
    evidence['audit_w9']=[row['test'] for row in fault['failures']]
    assert 'test_ps_audit_w9' in evidence['audit_w9']
    from wasm_suite import wasm_suite
    evidence['wasm_tests']=wasm_suite(run,laser,src+tests)
    assert evidence['wasm_tests']==ok
    if mode=='k-only':
        write_evidence()
        return
    assert mode in ('check','strict','differential','mutations')
    from negative import challenges
    challenges(root,work,src,tests,run,laser,evidence)
    if mode in ('mutations','differential'):
        write_evidence()
        return
    from integration import integrated
    try:
        passed=integrated(run,evidence)
    finally:
        write_evidence()
    if not passed or (mode=='strict' and not evidence['rung3_passed']):
        sys.exit('Dependent check failed. See the stock and adapter logs in $WORK.')
if __name__=='__main__': main()
