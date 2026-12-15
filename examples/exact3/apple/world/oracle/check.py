from pathlib import Path as P
import json, os, re, shutil, subprocess, sys, platform, shlex

env = os.environ
root = P.cwd()
work = P(env['CARGO_TARGET_DIR']).resolve() / 'aw'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
commands = []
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
    return p.stdout if args[0]=='cargo' else p.stdout+p.stderr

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
    data=run('cargo','run','--release','--offline','--locked','--quiet','-p','exact-apple-world','--bin','vectors',cwd=dst/'game')
    if mode=='refresh': P('oracle/vectors.txt').write_text(data)
    assert data==P('oracle/vectors.txt').read_text()
    probes()

def probes():
    from harvest import private_cases
    data=private_cases(tree('integrated'),run)
    if mode in ('refresh','capture'): P('oracle/answers.txt').write_text(data)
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
    if mode in ('check','refresh'): oracle()
    if mode=='capture': probes()
    rows,suite=tests()
    more=P('oracle/answers.txt')
    if more.exists():
        cases=more.read_text().splitlines()
        rows+=len(cases)
        for i in range(0,len(cases),24):
            suite+=f'\npub fn test_aw_probes_{i}() -> bool:\n\tfacets fuel\n'
            suite+=''.join(f'\tif not ({v}): return false\n' for v in cases[i:i+24])
            suite+='\treturn true\n' 
    suite+='\n'+'\n'.join(p.read_text() for p in sorted(P('oracle').glob('*.lsrk')))
    (work/'tests.lsrk').write_text(suite)
    (work/'suite.lsrk').write_text(source+suite)
    result=run(laser,'test','suite.lsrk')
    print(result[-400:])
    m=re.search(r'3-arm parity test .*: (\d+)/(\d+) passed',result)
    assert m and m[1]==m[2] and int(m[1])>0
    if mode=='replay': return
    checked=json.loads(run(laser,'verify','world.lsrk','--lean','--json'))
    assert checked['ok'] and checked['lean_certify_ok'] and checked['verification_mode']=='lean4'
    build=run(laser,'build','world.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libworld.a')
    sites=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',build)
    assert sites and int(sites[1])==checked['lean_approved_sites']
    if mode=='k': return
    if mode in ("integrate","check"):
        from integrate import exercise
        integration=exercise(tree,work,run)
        if mode=="integrate":
            (work/"integration.json").write_text(json.dumps(integration,indent=2))
            sys.exit(0 if all(x["ok"] for x in integration.values()) else 1)
    else: integration={}
    evidence=dict(rust_pin=env['EXACT3_PIN'], compiler_pin=env['K_PIN'],rustc=run('rustc','--version').strip(),
        host=platform.platform(),commands=commands,integration=integration,
        rung1=dict(approved=int(sites[1]),total=int(sites[2]),residual=int(sites[3])),
        differential=dict(vectors=rows,tests=int(m[1]),arms=['optimized','sanitizers','Pilot']))
    P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
