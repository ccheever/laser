import json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'lo_process'
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
vectors = Path('oracle/vectors.json')
source = '\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())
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
    if mode=='freeze':
        vectors.write_text(''.join(json.dumps(r)+'\n' for r in fresh))
    assert fresh==rows(), 'Rust answers changed'
    return dict(command=' '.join(cmd),vectors=len(fresh))

def rows():
    return [json.loads(line) for line in vectors.read_text().splitlines()]

def literal(s):
    return 'b"'+''.join('\\x%02x'%b for b in s.encode())+'"'

def tests():
    lines=[]
    for i,(kind,s,*v) in enumerate(rows()):
        if kind=='scrub':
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
    (d/'replay.lsrk').write_text(src+'\n'+tests())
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

def main():
    shutil.copy(os.environ.get('LO_TYPES','../types.lsrk'),d)
    if mode=='bench': return bench()
    if mode=='fault':
        exercise(source)
        return
    evidence=dict(exact3=os.environ['EXACT3_PIN'],laser=os.environ['K_PIN'],
                  host=platform.platform(),rustc=run(['rustc','--version']).strip(),passed=False)
    assert evidence['rustc'].split()[1] in (tree/'rust-toolchain.toml').read_text()
    evidence['oracle']=capture()
    evidence['rung1']=build()
    replay=exercise(source)
    faults=[('RUSTFLAGS','RUSTFLAGx'),('return 2','return 1'),('left>0','left>1')]
    for old,new in faults:
        assert old in source
        exercise(source.replace(old,new,1),True)
    evidence['rung2']=dict(replay=replay,refused=faults)
    evidence['rung3']=dict(dependents=[],established=False)
    evidence['passed']=True
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(evidence)

if mode!='fault':
    tree=Path(os.environ['RUST_TREE']).resolve()
with tempfile.TemporaryDirectory(dir=work) as temp:
    d=Path(temp)
    main()
