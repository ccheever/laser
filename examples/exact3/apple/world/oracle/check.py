from artifacts import report as artifact
from graph import graph,flatten
from pathlib import Path as P
import hashlib, json, os, re, shutil, subprocess, sys, platform, shlex

env = os.environ
root = P.cwd()
work = P(env['CARGO_TARGET_DIR']).resolve() / 'aw'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
commands = []
compiler_hash = hashlib.sha256(P(laser).read_bytes()).hexdigest()
def run(*args, cwd=work):
    cmd = shlex.join(map(str,args)).replace(laser, '$LASER').replace(str(work),'$WORK')
    commands.append(cmd)
    print(cmd, flush=True)
    child=env.copy()
    if args[0]==laser and env.get("HOSTED_SDK"): child["SDKROOT"]=env["HOSTED_SDK"]
    p = subprocess.run(args,cwd=cwd,capture_output=True,text=True,env=child)
    (work/('run%d.log'%len(commands))).write_text(p.stdout+p.stderr)
    if p.returncode:
        print(p.stdout[-3000:], p.stderr[-3000:])
        p.check_returncode()
    return p.stdout if args[0]=='cargo' and args[1] in ('build','run') else p.stdout+p.stderr

def tree(name):
    src=P(env['RUST_TREE']).resolve()
    dst=work/name
    dst.mkdir(exist_ok=True)
    for item in src.iterdir():
        if item.name in ('.git','target'): continue
        path=dst/item.name
        if item.name in ('game','apple'):
            if not path.exists(): shutil.copytree(item,path,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
        elif not path.exists() and not path.is_symlink(): path.symlink_to(item)
    crate=dst/'apple/world'
    shutil.rmtree(crate)
    shutil.copytree(src/'apple/world',crate)
    return dst

def oracle():
    dst=tree('reference')
    bins=dst/'apple/world/src/bin'
    bins.mkdir()
    from harvest import clock_cases
    (bins/'vectors.rs').write_text(P('oracle/vectors.rs').read_text().replace('/* HARVEST */',clock_cases(dst/'apple/world')))
    data=run('cargo','run','--offline','--locked','--quiet','-p','exact-apple-world','--bin','vectors',cwd=dst/'game')
    artifact('vectors.txt').write_text(data)
    assert data==P('oracle/vectors.txt').read_text()
    probes()

def probes():
    from harvest import private_cases
    data=private_cases(tree('integrated'),run)
    artifact('answers.txt').write_text(data)
    assert data==P('oracle/answers.txt').read_text()

def tests():
    lines=P('oracle/vectors.txt').read_text().splitlines()
    rows=[]
    for line in lines:
        kind,x,ok,n=line.split()
        assert kind=='event'
        rows.append(f'\tif not aw_check_event(bits: {x}, valid: {ok}, ns: {n}): return false')
    return len(rows), '''
fn aw_check_event(bits: u64, valid: bool, ns: u64) -> bool:
	let result=aw_event(bits)
	return result.valid==valid and result.ns==ns

pub fn test_aw_events() -> bool:
'''+ '\n'.join(rows)+'\n\treturn true\n'

def main():
    from join import join
    if mode=='check':
        for file in ('evidence.json','anchors.json','resume.json','contacts.json'):
            artifact(file).unlink(missing_ok=True)
        for name in ('stock','exact-apple-world'): (work/f'{name}.log').unlink(missing_ok=True)
    if mode in ('check','refresh'): oracle()
    if mode=='capture': probes()
    source=join()
    (work/'world.lsrk').write_text(source)
    if mode=='bench':
        from native import link
        run(laser,'build','world.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libworld.a')
        dst=tree('measure')
        crate=dst/'apple/world'
        link(crate,work,crate/'src/bin/bindings/mod.rs')
        shutil.copyfile('oracle/bench.rs',crate/'src/bin/bench.rs')
        data=run('cargo','run','--release','--offline','--locked','-p','exact-apple-world','--bin','bench',cwd=dst/'game')
        print('event_time 1048576 conversions per arm, stack input 8192 bytes, no per-event heap')
        print('pair rust_ns k_ns checksum')
        print(data)
        return
    rows,suite=tests()
    more=P('oracle/answers.txt')
    if more.exists():
        cases=more.read_text().splitlines()
        rows+=len(cases)
        for i in range(0,len(cases),24):
            suite+=f'\npub fn test_aw_probes_{i}() -> bool:\n\tfacets fuel\n'
            suite+=''.join(f'\tif not ({v}): return false\n' for v in cases[i:i+24])
            suite+='\treturn true\n'
    suite+='\n'+'\n'.join(flatten(p.read_text()) for p in sorted(P('oracle').glob('*.lsrk')))
    (work/'tests.lsrk').write_text(suite)
    (work/'suite.lsrk').write_text(source+suite)
    result=run(laser,'test','suite.lsrk')
    print(result[-400:])
    m=re.search(r'3-arm parity test .*: (\d+)/(\d+) passed',result)
    assert m and m[1]==m[2] and int(m[1])>0
    if mode=='replay': return
    linked=graph(work,laser,run)
    checked=json.loads(run(laser,'verify','world.lsrk','--lean','--json'))
    assert checked['ok'] and checked['lean_certify_ok'] and checked['verification_mode']=='lean4'
    build=run(laser,'build','world.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libworld.a')
    sites=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',build)
    assert sites and int(sites[1])==checked['lean_approved_sites']
    from portable import wasm, math_check, vendored
    if mode=='wasm':
        wasm(work,run,laser)
        return
    if mode=='mutations':
        from survey import survey
        data=survey(work)
        (work/'mutations.json').write_text(json.dumps(data,indent=2))
        sys.exit(int(any(row['unresolved'] for row in data.values())))
    if mode in ('k','capture','refresh'): return
    from integrate import compare_runs
    if mode=='integrate':
        _,data=compare_runs(work,run,tree)
        (work/'integration.json').write_text(json.dumps(data,indent=2))
        sys.exit(int(not all(x['comparison']['ok'] for x in data.values())))
    if mode!='check': raise SystemExit('unknown check mode')
    from regressions import run_checks
    run_checks(work)
    from harvest import generated
    from survey import survey
    vendor=vendored()
    wa=wasm(work,run,laser)
    math=math_check(work,run,laser)
    from bypass import audit
    negatives=audit(work,run)
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=1) as pool:
        mutations=pool.submit(survey,work)
        random=generated(tree('integrated'),work,run)
        stock,integration=compare_runs(work,run,tree)
        data=mutations.result()
    # Record both outcomes even if the stock host fails and the overlay passes.
    write_evidence(linked,source,sites,rows,int(m[1]),vendor,wa,math,random,stock,integration,data,negatives)

def write_evidence(linked,source,sites,rows,test_count,vendor,wa,math,random,stock,integration,data,negatives):
    assert compiler_hash==hashlib.sha256(P(laser).read_bytes()).hexdigest(), 'compiler changed during check'
    failures=[name for name,group in data.items() if group['unresolved']]
    rustc=run('rustc','--version').strip()
    compiler=run('printenv','K_PIN').strip()
    pin=run('printenv','EXACT3_PIN').strip()
    assert len(pin)==40 and len(compiler)==40
    passed=all(x['comparison']['ok'] for x in integration.values()) and not failures
    evidence=dict(rust_pin=pin,compiler_pin=compiler,rustc=rustc,
        compiler_sha256=compiler_hash,
        source_sha256=hashlib.sha256(source.encode()).hexdigest(),
        host=platform.platform(),commands=commands,ok=passed,
        vendor=vendor,bypass=negatives,linked=linked,rung1=dict(approved=int(sites[1]),total=int(sites[2]),residual=int(sites[3])),
        differential=dict(vectors=rows,tests=test_count,arms=['optimized','sanitizers','Pilot'],
            generated=random,math=math,wasm=wa),mutations=data,unresolved=failures,
        stock=stock,integration=integration)
    artifact('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print('wrote',artifact('evidence.json'),'unresolved mutation groups',failures,flush=True)
    sys.exit(int(not passed))

if __name__=='__main__': main()
