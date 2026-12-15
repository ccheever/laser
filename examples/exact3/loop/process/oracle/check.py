import json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'lo_process'
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
vectors = Path('oracle/vectors.json')
source = '\n'.join(line for p in Path('order').read_text().splitlines() for line in Path(p).read_text().splitlines() if not line.startswith('from '))
cargo = ['cargo','test','--offline','--locked','-p','exact-loop','--lib','--']
filters = ['process::tests::','tests::environment::','lock_excludes_second_writer',
           'expired_lease_refuses_landing','--test-threads=1']

def run(cmd, cwd=root, fail=False, **env):
    p = subprocess.run(cmd, cwd=cwd, env=dict(os.environ,**env),
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if bool(p.returncode) != fail:
        print(p.stdout,flush=True)
        raise RuntimeError(str(cmd))
    return p.stdout

def overlay(kind):
    dest = work/kind
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name not in ('.git','target','loop') and not (dest/p.name).is_symlink():
            (dest/p.name).symlink_to(p)
    if (dest/'loop').exists():
        shutil.rmtree(dest/'loop')
    shutil.copytree(tree/'loop',dest/'loop',symlinks=True)
    return dest

def capture():
    dest = overlay('capture')
    with (dest/'loop/src/process.rs').open('a') as f:
        f.write('\n'+Path('oracle/capture.rs').read_text())
    cmd = cargo + ['process::lo_process_vectors','--exact']
    log = run(cmd,dest,CARGO_TARGET_DIR=str(work/'rust-capture'), LO_VECTORS=str(work/'fresh.json'))
    assert '1 passed' in log
    fresh = json.loads((work/'fresh.json').read_text())
    assert len(fresh)>=200
    if mode in ('freeze','harvest'):
        vectors.write_text(''.join(json.dumps(r)+'\n' for r in fresh))
    assert fresh==rows(), 'Rust answers changed'
    return dict(command=' '.join(cmd),vectors=len(fresh))

def rows():
    return [json.loads(line) for line in vectors.read_text().splitlines()]

def literal(s):
    return 'b"'+''.join('\\x%02x'%b for b in (s.encode() if isinstance(s,str) else s))+'"'

def tests():
    lines=[]
    for i,(kind,s,*v) in enumerate(rows()):
        if kind=='config':
            lines.append(f'\tif lo_process_test_config(doc: {literal(s)}, expected: {literal(v[2])}, child: {str(v[0]).lower()}, err: {v[1]})!=0: return {i+1}')
            continue
        if kind=='lossy':
            lines.append(f'\tif not lo_process_test_lossy(src: {literal(bytes(v[0]))}, expected: {literal(v[1])}): return {i+1}')
            continue
        if kind=='run':
            merged,lossy,stop,expire,seen,out=v
            inp=int(merged).to_bytes(8,'little')+int(lossy).to_bytes(8,'little')
            code,timeout,ok,msg,err=0,False,False,'',0
            if isinstance(out,str):
                err={'pending':108,'budget-exceeded: no time to start a command':106,'helper output is not UTF-8':131}[out]
            else:
                ok,timeout,code,msg=out
            stdout=bytes(seen or [])
            stderr=b''
            if not merged and code==7:
                assert stdout==b'outerr'
                stdout,stderr=stdout[:3],stdout[3:]
            lines.append(f'\tif lo_process_test_run(input: {literal(inp)}, stdout: {literal(stdout)}, stderr: {literal(stderr)}, expected: {literal(msg)}, stop_at: {stop}, expire_at: {expire}, refused: {err}, code: {code or 0}, timed: {int(timeout)}, success: {int(ok)}, observed: {str(seen is not None).lower()})!=0: return {i+1}')
            continue
        if kind=='pid':
            expr=f'lo_process_pid({literal(s)})'
        elif kind=='busy':
            lines.append(f'\tif not lo_process_test_busy(data: {literal(s)}, expected: {literal(v[0])}): return {i+1}')
            continue
        elif kind=='saturate':
            expr='lo_process_add(a: 20, b: 0xffffffffffffffff)'
        elif kind=='scrub': 
            expr=f'lo_process_scrubbed({literal(s)})'
        elif kind=='reason':
            expr=f'lo_process_reason({literal(s)})'
        else:
            assert kind=='tail'
            expr=f'lo_process_tail(s: {literal(s)}, limit: {v[0]})'
        lines.append(f'\tif {expr}!={str(v[-1]).lower()}: return {i+1}')
    return '\n'.join('pub fn test_lo_process_rows_%s() -> u32:\n'%i+
        '\n'.join(lines[i:i+24])+'\n\treturn 0\n' for i in range(0,len(lines),24))

def exercise(src,fail=False):
    (d/'replay.lsrk').write_text('from "digest.lsrk" import base_sha256\n'+src+'\n'+Path('oracle/config_tests.lsrk').read_text()+'\n'+Path('oracle/lease_tests.lsrk').read_text()+'\n'+Path('oracle/run_tests.lsrk').read_text()+'\n'+Path('oracle/reap_tests.lsrk').read_text()+'\n'+tests())
    cmd=[laser,'test','replay.lsrk','--json']
    result=json.loads(run(cmd,d,fail))
    if fail:
        assert result['failed']>0 and not result['ok']
    else:
        assert result['ok'] and result['passed'] and len(result['arms'])==3
    return dict(command='laser '+' '.join(cmd[1:]),passed=result['passed'],arms=result['arms'])

def build():
    (d/'process.lsrk').write_text(source)
    info={}
    for name,opts in [('native',['--emit-abi','abi','--static-lib','libprocess.a']),
                      ('wasm',['--target=wasm32','-o','process.wasm'])]:
        cmd=[laser,'build','process.lsrk','--release','--lean',*opts,'--json']
        report=json.loads(run(cmd,d))
        assert report['ok'] and report['verification_mode']=='lean4'
        info[name]=dict(command='laser '+' '.join(cmd[1:]),approved=report['lean_approved'],
                        residual=report['lean_total']-report['lean_approved'])
    cmd=[laser,'build','digest.lsrk','--release','--lean','--emit-abi','digest_abi','--static-lib','libdigest.a','--json']
    report=json.loads(run(cmd,d))
    assert report['ok'] and report['verification_mode']=='lean4'
    info['digest']=dict(command='laser '+' '.join(cmd[1:]),approved=report['lean_approved'],
                        residual=report['lean_total']-report['lean_approved'])
    return info

def bench():
    build()
    body=(tree/'loop/src/process.rs').read_text()
    start=body.index('pub(crate) fn scrubbed')
    (d/'scrub.rs').write_text(body[start:body.index('\n}',start)+2])
    (d/'names').write_text(''.join(r[1]+'\n' for r in rows() if r[0]=='scrub'))
    shutil.copy('oracle/bench.rs',d)
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=process'],d)
    lines=['pair,engine,positive,elapsed_ns,peak_rss_bytes']
    for i in range(7):
        for engine in (('rust','k') if i%2==0 else ('k','rust')):
            mac=platform.system()=='Darwin'
            cmd=['/usr/bin/time']+(['-l'] if mac else ['-f','%M maximum resident set size'])
            output=run(cmd+['./bench',engine],d)
            count,ns=output.splitlines()[0].split()
            assert int(count)==20000*sum(r[-1] for r in rows() if r[0]=='scrub')
            rss=int(re.search(r'(\d+)\s+maximum resident set size',output)[1])*(1 if mac else 1024)
            lines.append(f'{i},{engine},{count},{ns},{rss}')
    data='\n'.join(lines)+'\n'
    print(data)
    Path('oracle/bench.csv').write_text(data)

def integration():
    import adapter
    dest=overlay('adapter')
    adapter.install(dest,d)
    cmd=cargo+filters
    logs={}
    for kind,cwd in [('adapter',dest),('stock',tree)]:
        for name in ['src/process_tests.rs','src/tests/environment.rs','tests/support/mod.rs']:
            assert (cwd/'loop'/name).read_bytes()==(tree/'loop'/name).read_bytes()
        env=dict(os.environ)
        if kind=='adapter': env['CARGO_TARGET_DIR']=str(work/'rust-adapter')
        p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env=env)
        (work/(kind+'.log')).write_text(p.stdout)
        names=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',p.stdout,re.M))
        if len(names)!=13:
            print(p.stdout[-3500:])
            raise RuntimeError(kind+' missing tests')
        logs[kind]=dict(passed=sum(v=='ok' for v in names.values()),exit=p.returncode,
                        failed=[k for k,v in names.items() if v=='FAILED'])
        print(kind,logs[kind],flush=True)
        if p.returncode:
            output=p.stdout[p.stdout.index('failures:'):]
            print(output[:1400],flush=True)
            logs[kind]['output']=re.sub(r'\(\d{5,}\)', '(thread)',output[:1400])
    return dict(command=' '.join(cmd),tests=logs,established=False,dependents=[])

def main():
    shutil.copy('vendor/base/digest.lsrk',d)
    shutil.copy(os.environ.get('LO_TYPES','../types.lsrk'),d)
    if mode=='integration':
        build()
        return integration()
    if mode=='bench': return bench()
    if mode=='fault':
        exercise(source)
        return
    evidence=dict(exact3=os.environ['EXACT3_PIN'],laser=os.environ['K_PIN'],
                  host=platform.platform(),rustc=run(['rustc','--version']).strip(),passed=False)
    assert evidence['rustc'].split()[1] in (tree/'rust-toolchain.toml').read_text()
    evidence['oracle']=capture()
    if mode=='harvest': return
    evidence['rung1']=build()
    result=run(['node','oracle/wasm.js',d/'process.wasm',vectors])
    evidence['wasm']=dict(command='node oracle/wasm.js process.wasm oracle/vectors.json',comparisons=int(result))
    replay=exercise(source)
    faults=[('b"RUSTFLAGS"','b"RUSTFLAGx"'),('exceeded"): return 2','exceeded"): return 1'),('i>0 and left>0','i>0 and left>1'),('r[1]>=s[22]','r[1]>s[22]'),('s[28]=r[5]/1000','s[28]=r[5]/2000'),('src: b"\\xef\\xbf\\xbd"','src: b"\\xef\\xbf\\xbc"')]
    faults.extend([('pid>2147483647','pid>=2147483647'),('r[1]<s[20]','r[1]<=s[20]')])
    faults.extend([('tag: b"path", start: pos','tag: b"Path", start: pos')])
    for old,new in faults:
        print('mutating',old,flush=True)
        assert source.count(old)==1
        exercise(source.replace(old,new,1),True)
    evidence['rung2']=dict(replay=replay,refused=faults)
    evidence['rung3']=integration()
    evidence['rung3']['matched_stock']=evidence['rung3']['tests']['stock']['failed']==evidence['rung3']['tests']['adapter']['failed']
    evidence['passed']=all(x['exit']==0 for x in evidence['rung3']['tests'].values())
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(evidence)
    if not evidence['passed']:
        raise SystemExit(1)

if mode!='fault':
    tree=Path(os.environ['RUST_TREE']).resolve()
with tempfile.TemporaryDirectory(dir=work) as temp:
    d=Path(temp)
    main()
