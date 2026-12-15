import hashlib,lzma,re,shutil
import harvest,integrate,vectors,mutate
from link import libraries
import json, os, platform, shlex, struct, subprocess, sys, tempfile
from pathlib import Path

env = os.environ
src = Path.cwd()
rust = Path(env['RUST_TREE']).resolve() if env.get('RUST_TREE') else None
laser = str(Path(shutil.which(env['LASER'])).resolve())
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = Path(tempfile.mkdtemp(prefix='dash.', dir=env['TMPDIR']))
print(work)
evidence = dict(host=platform.platform(),rungs={'1':[], '2':[], '3':[]},ok=False)

def revision(root):
    return subprocess.check_output(['git','-C',root,'rev-parse','--verify','HEAD'],text=True).strip()

def provenance():
    # The binary can be installed separately from the build checkout.
    root=Path(env.get('LASER_SOURCE',Path(laser).parent)).resolve()
    compiler=env.get('K_PIN') or env.get('LASER_PIN') or revision(root)
    evidence.update(compiler_pin=compiler,
                    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
                    compiler_source=('$K_PIN' if env.get('K_PIN') else '$LASER_PIN' if env.get('LASER_PIN') else 'git -C $LASER_SOURCE rev-parse --verify HEAD'),
                    rustc=run(0,'rustc','--version').strip(),
                    exact3_pin=env.get('EXACT3_PIN') or revision(rust))
    print(evidence['rustc'],compiler)
    pin=(rust/'rust-toolchain.toml').read_text()
    expected=re.search(r'channel\s*=\s*"([^"]+)"',pin)[1]
    assert evidence['rustc'].split()[1]==expected,(expected,evidence['rustc'])

def norm(s):
    for k,v in [(work,'$WORK'),(src,'$CRATE'),(rust,'$RUST_TREE'),(target,'$CARGO_TARGET_DIR'),(laser,'$LASER')]:
        if k is not None: s=s.replace(str(k),v)
    return s

def run(r,*args,cwd=work,refuse=False,stdin=None):
    cmd=list(map(str,args))
    entry=dict(command=norm(shlex.join(cmd)),cwd=norm(str(cwd)))
    if r: evidence['rungs'][str(r)].append(entry)
    if refuse: entry['expected_refusal']=True
    if stdin: entry['stdin']=stdin
    if r: print(entry['command'][:150])
    with open(work/stdin if stdin else os.devnull,'rb') as f:
        p=subprocess.run(cmd,cwd=cwd,text=True,stdin=f,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    entry['exit']=p.returncode
    log=p.stdout
    (work/'last.log').write_text(log)
    if bool(p.returncode)!=refuse:
        print(log[-3000:])
        entry['failure']=norm(log[-3000:])
        raise RuntimeError(entry["command"])
    if '--json' in cmd:
        j=json.loads(log)
        if 'passed' in j:
            assert sorted(j['arms'])==['native-asan-ubsan','native-o3','pilot']
            assert (j['failed']>0)==refuse and (refuse or j['passed']>0)
            entry.update(passed=j['passed'],failed=j['failed'],arms=j['arms'])
        else:
            assert j['lean_certify_ok'] and j['verification_mode']=='lean4'
            entry.update(sites=j['lean_total_sites'],approved=j['lean_approved_sites'],residual=len(j['lean_residuals']))
    return log

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def accept():
    args=libraries(run,rust,['exact-canvas-painter-dash'],release=True)
    run(2,'rustc','--edition=2024',src/'oracle/accept.rs',*args,'-Cpanic=abort','-o','accept')
    vectors=run(2,'./accept')
    path=src/'oracle/accept.txt'
    assert vectors==path.read_text()
    data=bytearray()
    for line in vectors.splitlines():
        status,*words=line.split()
        data.extend([int(status),len(words)])
        for w in words: data.extend(struct.pack('<Q',int(w,16)))
    evidence['accept_vectors']=len(vectors.splitlines())
    code=(src/'accept.lsrk').read_text()
    (work/'accept.lsrk').write_text(code)
    run(1,laser,'build','accept.lsrk','--lean','--release','--target=wasm32','-o','accept.wasm')
    assert run(2,'node',src/'oracle/wasm.js',path).strip()==f"{evidence['accept_vectors']} wasm statuses"
    evidence['wasm_statuses']=evidence['accept_vectors']
    code+=(src/'pattern.lsrk').read_text()
    (work/'pattern.lsrk').write_text(code)
    run(1,laser,'verify','pattern.lsrk','--lean','--json')
    test=code+'\nconst DASH_CASES: Slice[u8]='+literal(data)+'\n'+(src/'oracle/accept.lsrk').read_text()
    (work/'accept.lsrk').write_text(test)
    run(2,laser,'test','accept.lsrk','--json')
    for i,(before,after) in enumerate([('n>=0.0','n>0.0'),('count%2!=0','count%2==0'),('period>zero','period>=zero'),('0x7f800000','0x7fffffff')]):
        name=f'bad{i}.lsrk'
        assert test.count(before)==1
        (work/name).write_text(test.replace(before,after))
        run(2,laser,'test',name,'--json',refuse=True)

def join(*parts):
    return '\n'.join((src/(p+'.lsrk')).read_text() for p in parts)+'\n'

def joined():
    code=join('vendor/base/libm/remainder','vendor/base/libm/roots','vendor/gpu/painter/types','vendor/gpu/painter/path',
        'vendor/canvas/types','vendor/canvas/codes','vendor/canvas/list','vendor/canvas/geom',
        'vendor/canvas-painter/types','types','cursor','accept','pattern','measure','walk','dash')
    names=re.findall(r'^(?:pub )?(?:fn|record|sum|owner|const) (\w+)',code,re.M)
    assert len(set(names))==len(names)
    return code

def core(k_only=False):
    code=joined()
    (work/'dash.lsrk').write_text(code)
    run(1,laser,'verify','dash.lsrk','--lean','--json')
    (work/'unit.lsrk').write_text(code+join('unit'))
    run(1,laser,'verify','unit.lsrk','--lean','--json')
    run(1,laser,'build','unit.lsrk','--owner','DashUnit','--lean','--release','--emit-abi','abi','--static-lib','libunit.a')
    if k_only: return code
    env['DASH_ABI']=str(work/'abi/unit.rs')
    run(2,'rustc','--edition=2021',src/'oracle/owner.rs','-L',work,'-lstatic=unit','-o','owner')
    owner=run(2,'./owner').splitlines()
    assert owner==['owner sequence passed']
    evidence['owner_sequences']=len(owner)
    # Retain this compiler failure separately from the native gate.
    p=subprocess.run([laser,'build','dash.lsrk','--target=wasm32','--release','--lean','-o','dash.wasm'],
                      cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/'wasm.log').write_text(p.stdout)
    evidence['wasm_cut']=dict(command='$LASER build dash.lsrk --target=wasm32 --release --lean -o dash.wasm',
                              exit=p.returncode,output=norm(p.stdout[:500]))
    if p.returncode:
        assert 'LaserArena' in p.stdout
        print('Wasm cutter unavailable:',p.stdout.splitlines()[1])
    return code

def canvas_exchange(code):
    canvas=code+join('vendor/gpu/painter/stroke','vendor/canvas-painter/store','vendor/canvas-painter/shapes',
                     'vendor/canvas-painter/strokes','vendor/canvas-painter/dashes','oracle/canvas')
    (work/'canvas.lsrk').write_text(canvas)
    run(2,laser,'test','canvas.lsrk','--json')
    assert canvas.count('dst[1]=credit')==1
    (work/'credit.lsrk').write_text(canvas.replace('dst[1]=credit','dst[1]=credit-1'))
    run(2,laser,'test','credit.lsrk','--json',refuse=True)

def cursor_guard():
    # The original source test can only scan Rust. Check K collection reads
    # separately, including a deliberately unmetered access.
    parts=('dash','measure','walk','unit','pattern','accept')
    outside=join(*parts)
    bypass=re.compile(r'\b(gaps|paths|pieces|chords|staged)\s*(?:\.\s*at\s*\(|\[)')
    assert not bypass.search(outside)
    assert bypass.search(outside+'let bypass=chords.at(0)')
    evidence['cursor_guard']=dict(files=len(parts),seeds=len(bypass.findall(outside+'let bypass=chords.at(0)')))

def differential(code):
    cursor_guard()
    canvas_exchange(code)
    passed=harvest.harvest(run,rust,work,src,target)
    evidence['rungs']['2'][-1].update(passed=passed)
    evidence['refusal_precedence']=int((work/'precedence').read_text())
    evidence['math']={}
    for line in (work/'math.tsv').read_text().splitlines():
        name,n,diff,ulp=line.split()
        assert int(n)>0
        evidence['math'][name]=dict(libm_matches=int(n),platform_differences=int(diff),max_ulp=int(ulp))
    assert len(evidence['math'])==3
    frozen=src/'oracle/vectors.bin.xz'
    digest=hashlib.sha256()
    with lzma.open(frozen) as expected, (work/'vectors.bin').open('rb') as actual:
        while True:
            chunk=expected.read(1048576)
            assert chunk==actual.read(1048576), 'stock vectors changed'
            if not chunk: break
            digest.update(chunk)
    chosen,manifest=vectors.select(work)
    (work/'frames.txt').write_text(manifest)
    count=len(manifest.splitlines())
    evidence.update(frames=count,three_arm_frames=len(chosen),frames_sha256=digest.hexdigest())
    extra=join('oracle/adapter/inspect','oracle/replay')
    full=code+extra
    (work/'replay.lsrk').write_text(full)
    (work/'subset.lsrk').write_text(full+join('oracle/private')+vectors.tests(chosen,literal))
    run(2,laser,'test','subset.lsrk','--json')
    assert evidence['rungs']['2'][-1]['passed']==len(chosen)+join('oracle/private').count('pub fn test_')
    # Exercise the actual publication decision at the ABI boundary without
    # constructing a 16 GiB loan. M19 used to survive a predicate-only test.
    guard='if ok and dash_reply_fits(words): return 0'
    assert code.count(guard)==1
    case=next(t for t in join('oracle/private').split('\n\n') if t.startswith('pub fn test_dash_publication_status('))
    (work/'unchecked.lsrk').write_text(code.replace(guard,'if ok: return 0')+case+'\n')
    log=run(2,laser,'test','unchecked.lsrk','--json',refuse=True)
    assert json.loads(log)['failed']==1
    evidence['reply_guard_rejected']='M19'
    run(2,laser,'build','replay.lsrk','--lean','--release','--emit-abi','replayabi','--static-lib','libreplay.a')
    run(2,'clang','-O3','-ffp-contract=off','-Ireplayabi','-c',src/'oracle/replay.c','-o','main.o')
    run(2,'clang','main.o','libreplay.a','-lm','-o','native')
    assert run(2,'./native',stdin='vectors.bin').strip()==f'{count} frames'
    evidence['rungs']['2'][-1]['passed']=count
    run(2,laser,'build','replay.lsrk','--lean','--release','--force-all-checks','--emit-abi','forced')
    run(2,'clang','-O0','-ffp-contract=off','-fsanitize=address,undefined','-fno-sanitize-recover=all',
        '-Iforced',src/'oracle/replay.c','forced/replay.c','-lm','-o','sanitized')
    assert run(2,'./sanitized',stdin='vectors.bin').strip()==f'{count} frames'
    evidence['rungs']['2'][-1]['passed']=count
    mutate.mutations(run,laser,work,code,extra,evidence)
    evidence['mutations_rejected']=sum(bool(e.get('expected_refusal')) for e in evidence['rungs']['2'])

def integrated(code):
    (work/'unit.lsrk').write_text(code+join('oracle/adapter/inspect','unit','oracle/adapter/fixture'))
    run(3,laser,'build','unit.lsrk','--lean','--release','--owner','DashUnit','--emit-abi','testabi','--static-lib','libunit.a')
    integrate.loans(run,rust,work,src,evidence)
    integrate.limits(run,rust,work,src,target,evidence)
    integrate.integrated(run,rust,work,src,evidence)

if __name__=='__main__':
    if sys.argv[1:]==['probe']:
        import probe
        probe.probe(run,src,work,laser,join,joined())
        sys.exit(0)
    if sys.argv[1:]==['k-only']:
        core(k_only=True)
        print('Built the native DashUnit library in',work)
        sys.exit(0)
    if rust is None: sys.exit('Set RUST_TREE to the Exact3 checkout')
    provenance()
    if sys.argv[1:]==['bench']:
        import bench
        core()
        bench.bench(run,src,work,target,rust)
        sys.exit(0)
    if sys.argv[1:]: sys.exit('usage: check.sh [k-only|bench|probe]')
    try:
        accept()
        code=core()
        differential(code)
        integrated(code)
        mutate.owners(run,laser,src,work,code+join('unit'),evidence)
        evidence['ok']=True
    finally:
        print('Evidence',work/'evidence.json')
        (work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
