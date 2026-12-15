import hashlib, json, os, platform, re, struct, subprocess, sys, tempfile
from pathlib import Path
from overlay import geometry, private, adapter, work, game, log, capture, root, crate, overlay
from join import joined
env=os.environ
laser=env['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
work.mkdir(exist_ok=True,parents=True)
env['TMPDIR']=str(work)
env['PS_LOG']=str(log)
if platform.system()=='Darwin':
    linker=work/'native_ld'/'ld64.lld'
    linker.parent.mkdir(exist_ok=True)
    if not linker.exists(): linker.symlink_to(subprocess.check_output(['xcrun','-f','ld'],text=True).strip())
    env['PATH']=str(linker.parent)+os.pathsep+env['PATH']
evidence=dict(host=platform.platform(),compiler=env['K_PIN'],rust=env['EXACT3_PIN'],commands=[])
def run(*args,cwd=work,reject=False):
    args=list(map(str,args))
    cmd=' '.join(args).replace(laser,'$LASER').replace(str(root),'oracle').replace(str(work),'$WORK')
    print(cmd,flush=True)
    p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    s=p.stdout
    entry=dict(command=cmd,exit=p.returncode)
    evidence['commands'].append(entry)
    if args[:2]==['cargo','test']:
        entry['passed']=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',s)))
        entry['ignored']=sum(map(int,re.findall(r'(\d+) ignored;',s)))
        print('passed',entry['passed'],'ignored',entry['ignored'],flush=True)
        assert entry['passed'] or p.returncode
    if reject:
        if p.returncode==0 or 'pilot=' not in s: raise RuntimeError('undetected or invalid mutation\n'+s[-2000:])
        entry['refused_by']=re.findall('FAIL (test_\\w+)',s)[:3]
    elif p.returncode: raise RuntimeError(s[-4500:])
    return s.strip()
def cargo(*args):
    return run('cargo','test','--locked','--offline',*args,cwd=game)
def rows(data):
    i=0
    while i<len(data):
        op,n,m=struct.unpack_from('<III',data,i)
        j=i+12+4*(n+m)
        assert j<=len(data)
        yield data[i:j]
        i=j
def harvest():
    capture()
    tiers=['-p','exact-game-physics-2d','-p','exact-game-physics-3d']
    cargo(*tiers,'--test','source_ground','--','--include-ignored','--test-threads=2')
    cargo(*tiers,'--lib','--','harvest::boundaries','sources::mutations::','--test-threads=2')
    private()
    geometry()
    cargo('-p','exact-game-physics-sources','--lib')
    assert (work/'geometry.lsrk').read_bytes()==(root/'geometry.lsrk').read_bytes()
    assert (work/'private.lsrk').read_bytes()==(root/'private.lsrk').read_bytes()
    return b''.join(sorted(set(row for path in log.iterdir() for row in rows(path.read_bytes()))))
def suite(data):
    cases=list(rows(data))
    txt=(root/'replay.lsrk').read_text()
    for i in range(0,len(cases),64):
        literal=''.join('\\x%02x'%b for b in b''.join(cases[i:i+64]))
        txt+=f'\npub fn test_ps_batch_{i}() -> bool:\n\treturn ps_replay(b"{literal}")\n'
    return txt+'\n'+(root/'state.lsrk').read_text()+(root/'private.lsrk').read_text()+(root/'transaction.lsrk').read_text()+(root/'selection.lsrk').read_text()+(root/'geometry.lsrk').read_text()+(root/'terrain.lsrk').read_text()
def build(src):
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
    vectors=root/'windows.bin'
    if mode=='harvest':
        vectors.write_bytes(harvest())
        return
    data=vectors.read_bytes()
    tests=suite(data)
    evidence['window_vectors']=len(list(rows(data)))
    print(evidence['window_vectors'],'window vectors')
    if mode=='replay':
        with tempfile.TemporaryDirectory(dir=work) as d:
            Path(d,'suite.lsrk').write_text(src+tests)
            print(run(laser,'test','suite.lsrk',cwd=d)[-300:])
        return
    evidence.update(k_sha256=hashlib.sha256(src.encode()).hexdigest(),vectors_sha256=hashlib.sha256(data).hexdigest())
    build(src)
    (work/'suite.lsrk').write_text(src+tests)
    s=run(laser,'test','suite.lsrk')
    print(s[-260:])
    ok,total=map(int,re.search(r'(\d+)/(\d+) passed',s).groups())
    assert ok==total==tests.count('pub fn test_') and ok
    evidence['three_arm_tests']=ok
    evidence['wasm_rows']=int(run('node',root/'wasm.js',vectors))
    assert evidence['wasm_rows']==evidence['window_vectors']
    if mode=='k-only': return
    assert mode=='check'
    evidence['rustc']=run('rustc','--version')
    assert harvest()==data, 'Rust results differ from the committed trace'
    for i,(a,b) in enumerate(json.loads((root/'mutations.json').read_text())):
        assert a in src
        (work/'mutant.lsrk').write_text(src.replace(a,b,1)+tests)
        run(laser,'test','mutant.lsrk',reject=True)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if __name__=='__main__': main()
