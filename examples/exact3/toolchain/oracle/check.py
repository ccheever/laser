import os, sys, hashlib, json, subprocess, shlex, re, shutil, platform, tempfile
from pathlib import Path
from source import assemble, fixtures
from replay import replay, replay_walk, tree_packets

root=Path.cwd()
oracle=root/'oracle'
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'xtc'
laser=os.environ['LASER']
mode=sys.argv[1:] or ['full']
assert mode in [['full'],['bench'],['build'],['replay'],['harvest'],['mutate']]
if mode==['mutate']:
    temporary=tempfile.TemporaryDirectory(dir=work/'tmp')
    work=Path(temporary.name)
source=assemble(root,work)
sha=lambda data: hashlib.sha256(data).hexdigest()
rungs={str(i):{'commands':[]} for i in range(1,4)}
report={'scope':'payload binary checks only','host':platform.platform(),
        'compiler':os.getenv('K_PIN') or os.environ['LASER_PIN'],
        'compiler_sha256':sha(Path(shutil.which(laser)).read_bytes()),
        'source_sha256':sha(source.encode()),'rungs':rungs}
def record():
    if mode==['full']:
        info=dict(report)
        if info.get('sdk'): info['sdk']=Path(info['sdk']).name
        encoded=json.dumps(info,indent=2)
        for value,alias in [(str(work),'$WORK'),(str(root),'$CRATE'),(laser,'$LASER'),
                            (str(target),'$CARGO_TARGET_DIR'),(os.getenv('RUST_TREE',''),'$RUST_TREE')]:
            if value: encoded=encoded.replace(value,alias)
        (root/'evidence.json').write_text(encoded+'\n')

def run(rung,*args,refuse=False):
    args=[str(x) for x in args]
    env=os.environ.copy()
    if args[0]==laser and sys.platform=='darwin' and not env.get('XTC_SDK'):
        from sdk import sdk
        if 'sdk' not in report: report['sdk']=str(sdk())
        if report['sdk']: env['SDKROOT']=report['sdk']
    r=subprocess.run(args,cwd=work,capture_output=True,env=env)
    log=(r.stdout+r.stderr).decode(errors='replace')
    command=shlex.join(args)
    entry={'command':command,'exit':r.returncode}
    rungs[str(rung)]['commands'].append(entry)
    if refuse:
        if not r.returncode or not re.search(r'\bFAIL(?:ED)?\b|[0-9]+/[0-9]+ passed',log):
            raise RuntimeError(command+' mutation did not fail at replay\n'+log[-1200:])
        entry['expected']='test refusal'
    elif r.returncode:
        entry['failure']=log[-1600:]
        raise RuntimeError(command+'\n'+log[-1600:])
    return log

def tests(src, name='vectors',refuse=False):
    (work/(name+'.lsrk')).write_text(src+trial+checks)
    log=run(2,laser,'test',name+'.lsrk',refuse=refuse)
    if not refuse:
        assert f'{count+1}/{count+1} passed' in log,log[-1200:]
        print(count,'three-arm comparisons',flush=True)

trial=(oracle/'walk.lsrk').read_text()+'\n'+(oracle/'private.lsrk').read_text()
def prepare(rows):
    global checks,count
    walks=[json.loads(line) for line in (oracle/'directories.jsonl').read_bytes().splitlines()]
    packets=tree_packets(walks)
    (work/'packets.json').write_text(json.dumps(packets))
    (work/'probe.lsrk').write_text(source+trial)
    checks=replay(rows)+replay_walk(packets)
    count=len(rows)+len(packets)
    rungs['2']['directories']=len(packets)
    rungs['2']['binaries']=len(rows)
    rungs['2']['private_tests']=1

def check():
    global checks,count
    if mode==['mutate']:
        prepare([json.loads(x) for x in (oracle/'vectors.jsonl').read_bytes().splitlines()])
        for name in ['vectors.jsonl','wasm.js']:
            shutil.copyfile(oracle/name,work/name)
        run(1,laser,'build','probe.lsrk','--release','--lean','--target=wasm32','-o','xtc.wasm')
        result=run(2,'node','wasm.js')
        assert 'directory comparisons' in result
        return
    if mode==['replay']:
        rows=[json.loads(x) for x in (oracle/'vectors.jsonl').read_text().splitlines()]
        prepare(rows)
        tests(source)
        return
    run(1,laser,'verify','xtc.lsrk','--lean')
    built=run(1,laser,'build','xtc.lsrk','--release','--lean','--emit-abi','.','--static-lib','libxtc.a')
    lean=re.search(r'LEAN (\d+)/(\d+)',built)
    n,total=map(int,lean.groups())
    rungs['1'].update(approved=n,residual=total-n)
    print('Lean',n,total-n,'residual',flush=True)
    if mode==['build']: return
    tree=Path(os.environ['RUST_TREE']).resolve()
    report['rust']=os.environ['EXACT3_PIN']
    report['rustc']=run(2,'rustc','--version').strip()
    fixtures(tree,work)
    for f in ['Cargo.lock','main.rs','directories.rs','wasm.js']:
        shutil.copyfile(oracle/f,work/f)
    manifest=(oracle/'Cargo.toml').read_text().replace('reference/',str(tree)+'/')
    (work/'Cargo.toml').write_text(manifest)
    run(2,'cargo','rustc','--offline','--locked','--release','--','-L',work,'-l','static=xtc')
    exe=target/'release/xtc-oracle'
    if mode==['bench']:
        from bench import pairs
        pairs(exe)
        return
    answers=run(2,exe).encode()
    directories=run(2,exe,'directories').encode()
    walks=oracle/'directories.jsonl'
    committed=oracle/'vectors.jsonl'
    if mode==['harvest']:
        committed.write_bytes(answers)
        walks.write_bytes(directories)
        return
    assert directories==walks.read_bytes(),'Rust directory answers changed'
    assert answers==committed.read_bytes(),'Rust answers changed'
    (work/'vectors.jsonl').write_bytes(answers)
    rows=[json.loads(x) for x in answers.splitlines()]
    assert rows
    prepare(rows)
    rungs['2'].update(vectors=count,sha256=sha(answers))
    tests(source)
    rungs['2']['three_arm']=count
    if shutil.which('wasm-ld') and shutil.which('node'):
        run(1,laser,'build','probe.lsrk','--release','--lean','--target=wasm32','-o','xtc.wasm')
        log=run(2,'node','wasm.js')
        assert f'{len(rows)} wasm comparisons' in log and f'{count-len(rows)} directory comparisons' in log
        rungs['2']['wasm32']=count
    else:
        rungs['2']['wasm_skip']='missing wasm-ld or node'
    seeds=json.loads((oracle/'seeds.json').read_text())
    rungs['2']['mutations_refused']=0
    for i,(old,new) in enumerate(seeds):
        assert source.count(old)==1,old
        tests(source.replace(old,new),f'seed_{i}',True)
        rungs['2']['mutations_refused']+=1
    print(len(seeds),'mutations refused')
    rungs['3']['status']='pending'
try:
    check()
    report['passed']=True
finally:
    record()
