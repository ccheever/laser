from pathlib import Path
from audit import scan, controls
import os, sys, platform, struct, json, subprocess, shutil, collections, re, hashlib
s=Path(os.environ['S'])
r=Path(os.environ['R'])
laser=os.environ['LASER']
target=Path(os.environ['CARGO_TARGET_DIR'])/'release'
bench=sys.argv[1:]==['bench']
log=[]
evidence=dict(exact3=os.environ['EXACT3_PIN'],
    host=platform.platform(),commands=log,rungs={})
def run(*cmd,cwd=None,negative=False):
    cmd=list(map(str,cmd))
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE if '--message-format=json' in cmd else subprocess.STDOUT,text=True)
    if p.stderr and p.returncode: p.stdout+=p.stderr
    command=' '.join(cmd).replace(str(s),'$S').replace(str(r),'$R').replace(str(target),'$RELEASE').replace(laser,'$LASER')
    entry=dict(cmd=command,status=p.returncode)
    log.append(entry)
    if p.returncode and not negative: (s/"failure.log").write_text(p.stdout)
    if (p.returncode!=0)!=negative:
        print(p.stdout[-2400:])
        entry['output']=p.stdout[-2400:]
        raise RuntimeError(command)
    return p.stdout

def generate():
    sys.path.insert(0,"oracle")
    from artifacts import libraries
    messages=run('cargo','build','--offline','--locked','--release','--message-format=json','-p','exact-game-replay','-p','exact-game-core','-p','exact-game-data',cwd=r)
    shutil.copy(r/'src/keeper.rs',s/'original.rs')
    for name in ['tests','examples']: (s/name).symlink_to(r/name)
    for f in ['malformed/cases.rs','fixtures/legacy-input.capsule.hex']:
        shutil.copy(r/'tests'/f,s)
    for file in Path('oracle').glob('*.rs'):
        shutil.copy(file,s)
    from errors import prepare
    prepare(r,s)
    deps=libraries(messages)
    args=['rustc','--edition=2021','-O','-Coverflow-checks=yes',*deps]
    if bench: args+=['--cfg','bench','-L',s,'-lstatic=gr']
    os.environ["CARGO_PKG_NAME"]="exact-game-replay"
    run(*args,s/'stock.rs','-o',s/'stock',cwd=r)
    raw=run(s/'stock')
    if bench:
        print(raw,end='')
        (s/'bench.csv').write_text(raw)
        return
    (s/'vectors.txt').write_text(raw)
    assert raw==Path('oracle/vectors.txt').read_text(), 'stock replay vectors changed'
    return batches(raw),deps

def batches(raw):
    groups=collections.defaultdict(list)
    for line in raw.splitlines():
        family,data=line.split()
        groups[family].append(bytes.fromhex(data))
    evidence['vectors_sha256']=hashlib.sha256(raw.encode()).hexdigest()
    evidence['vectors']={k:len(v) for k,v in groups.items()}
    print('vectors',evidence['vectors'],flush=True)
    tests={}
    for family,rows in groups.items():
        test=''
        for start in range(0,len(rows),64):
            batch=rows[start:start+64]
            blob=b''.join(struct.pack('<I',len(row))+row for row in batch)
            literal=''.join(f'\\x{b:02x}' for b in blob)
            test+=f'''
@export_abi
pub fn test_gr_{family}_{start}() -> bool:
	let data=b"{literal}"
	var at: u32=0
	for i in 0..<{len(batch)}:
		let n=data.read_u32_le(at)
		let tail=data.tail(at+4)
		if not gr_check_{family}(tail.take(n)): return false
		at=at+4+n
	return at==data.len
'''
        tests[family]=test
    return tests

def reachable(source, root):
    # Compile an independent negative control from the same function bodies.
    # A changed call to the wrong helper still includes that helper.
    chunks=re.split(r'(?m)(?=^(?:@export_abi\n)?(?:pub )?fn )',source.replace('@export_abi\n',''))
    decls=[]
    funcs={}
    for chunk in chunks:
        pieces=re.split(r'(?m)(?=^(?:record |const |sum ))',chunk)
        m=re.match(r'(?:pub )?fn (\w+)',pieces[0])
        if m: funcs[m[1]]=pieces.pop(0)
        decls.extend(pieces)
    live=set()
    todo=[root]
    while todo:
        name=todo.pop()
        if name in live: continue
        live.add(name)
        todo.extend(n for n in re.findall(r'\b(\w+)\(',funcs[name]) if n in funcs)
    return '\n'.join(decls+[v for k,v in funcs.items() if k in live])

def joined():
    # The frozen base files keep their original import for native builds.
    # Both targets use one join because readers cross record boundaries.
    def source(path):
        data=Path(path).read_text()
        # Replay only decodes compact saves. Import the shared result
        # helpers without the encoder's 16 KiB hash table. The save
        # reader also needs only the version id from the roll provider.
        cut={'vendor/core/base/lz.lsrk':'fn gc_lz_hash(',
             'vendor/core/base/chance.lsrk':'fn gc_roll_utf8('}.get(path)
        if cut:
            assert data.count(cut)==1
            return data.split(cut)[0]
        return data
    src='\n'.join(source(f) for f in Path('modules').read_text().split())
    return re.sub(r'(?m)^from "fields.lsrk" import base_Decimal, base_Width$', '', src).replace('pub record ', 'record ')

def main():
    from providers import verify
    evidence['providers']=verify()
    if not 'build' in sys.argv:
        evidence['rustc']=run('rustc','--version').strip()
        assert evidence['rustc'].startswith('rustc 1.100.1 ')
    evidence['laser']=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    if 'build' not in sys.argv:
        from sweeps import verify_sweeps
        evidence['sweeps']=verify_sweeps(evidence['laser'])
    evidence['laser_sha256']=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    controls()
    body=joined()
    evidence['source_sha256']=hashlib.sha256(body.encode()).hexdigest()
    src=s/'gr.lsrk'
    evidence['audit']={'production':scan(body)}
    src.write_text(body)
    verified={}
    for arch in ('native64','wasm32'):
        data=json.loads(run(laser,'verify',src,'--lean','--target='+arch,'--json'))
        approved=data['lean_approved_sites']
        verified[arch]=dict(approved=approved,residual=data['lean_total_sites']-approved)
    evidence['rungs'][1]=verified
    print(verified,flush=True)
    run(laser,'build',src,'--lean','--release','--emit-abi',s/'abi','--static-lib',s/'libgr.a')
    if "build" in sys.argv: return
    result=generate()
    if bench: return
    tests,deps=result
    replay=Path('oracle/replay.lsrk').read_text()
    suite=s/'suite.lsrk'
    replay+=Path('oracle/pins.lsrk').read_text()
    portable=body+replay+''.join(tests.values())
    suite.write_text(portable)
    evidence['audit']['tests']=scan(suite.read_text())
    evidence['audit']['portable']=scan(portable)
    # Collect Rust integration independently of the native test linker.
    # Both checks must succeed for the full command to pass.
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=1) as worker:
        if "slice" not in sys.argv:
            from adapter.run import integrate
            integration=worker.submit(integrate,s,r,run,evidence,deps)
        try:
            wasm_suite=s/'portable.lsrk'
            wasm_suite.write_text(portable)
            run(laser,'build',wasm_suite,'--target=wasm32','--wasm-shim','oracle/wasm.c','--lean','--release','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',s/'suite.wasm')
            wasm=run('node','oracle/wasm.mjs',s/'suite.wasm')
            print(wasm,flush=True)
            evidence['parity']=parity(suite)
            print('3-arm parity tests passed', len(evidence['parity']), flush=True)
            mutations(body,replay,tests,wasm)
        finally:
            if "slice" not in sys.argv:
                integration.result()
                evidence['rungs'][3]=dict(status='partial', integrated=evidence.pop('integrated'),
                    remaining=['core handles','capsule graph','event labels','recorder lifetime','replay construction and recovery','rollback maps and worlds'],
                    adapter='oracle/adapter/',crate_complete=False)

def parity(path, negative=False):
    report=json.loads(run(laser,'test','--json','--native-timeout-ms','3600000',path,negative=negative))
    assert report['ok'] == (not negative) and report['entry_errors']==0
    assert report['arms']==['native-o3','native-asan-ubsan','pilot']
    entry,=report['entries']
    assert entry['path']==str(path) and entry['status']=='complete'
    statuses={t['name']:t['status'] for t in entry['tests']}
    assert statuses and set(statuses)==set(re.findall(r'pub fn (test_gr_\w+)\(',path.read_text()))
    assert set(statuses.values()) <= {'passed','failed'}
    assert ('failed' in statuses.values())==negative
    return statuses

def mutations(body,replay,tests,wasm):
    killed=[]
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        family,old,new=line.split('\t')
        assert body.count(old)==1,old
        mutant=s/'mutant.lsrk'
        changed=body.replace(old,new)+replay
        full=old in ('if data[i]==43: hi=0', 'at=end+3')
        if full:
            mutant.write_text(changed+''.join(tests.values()))
        else:
            mutant.write_text(reachable(changed,'gr_check_'+family)+tests[family])
        result=parity(mutant,negative=True)
        assert any(name.startswith('test_gr_'+family+'_') and status=='failed'
                   for name,status in result.items()), result
        if full:
            assert result.keys()==evidence['parity'].keys()
            evidence.setdefault('audit_mutations',{})[old]=dict(
                batches=len(result), failures=[k for k,v in result.items() if v=='failed'])
        killed.append(line)
        next(item for item in reversed(log) if item['cmd'].endswith('/mutant.lsrk'))['rejected']=line
    evidence['rungs'][2]=dict(vectors=sum(evidence['vectors'].values()),mutants=killed,wasm=wasm.strip(),
                              tests=sum(t.count('pub fn test_') for t in tests.values()))
    assert set(evidence['audit_mutations'])=={'if data[i]==43: hi=0','at=end+3'}
    print('mutations refused',len(killed),flush=True)
if __name__=='__main__':
    try:
        main()
        evidence['passed']=True
    finally:
        if not bench and "build" not in sys.argv:
            (s/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
