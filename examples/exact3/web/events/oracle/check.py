import os, sys, json, shutil, platform, subprocess, shlex, re
from pathlib import Path as P

env = os.environ
work = P(env['TMPDIR'])
laser = env['LASER']
report = dict(host=platform.platform(), rust_pin=env['EXACT3_PIN'], compiler_pin=env['K_PIN'],
              rung1={}, rung2={}, rung3={}, commands=[])
mode = sys.argv[1] if len(sys.argv)>1 else 'check'

def clean(s):
    for key in ('LASER','RUST_TREE','TMPDIR','CARGO_TARGET_DIR','LANE_ROOT','HOME'):
        if key in env:
            s = s.replace(env[key], '$'+key)
    return s

def run(*args, cwd=None, fail=False):
    cmd = clean(shlex.join(list(map(str,args))))
    report['commands'].append(cmd)
    print(cmd,flush=True)
    p = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    if bool(p.returncode)!=fail:
        raise RuntimeError(clean((p.stdout+p.stderr)[-4000:]))
    return p.stdout

def harvest():
    root = P(env['RUST_TREE'])
    tree = work/'reference'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src = tree/'web/src'
    library = (root/'web/src/lib.rs').read_text()+'\n#[cfg(test)] mod event_oracle;\n'
    (src/'lib.rs').write_text(library)
    shutil.copyfile('oracle/harvest.rs',src/'event_oracle.rs')
    env['EVENT_VECTORS']=str(work/'actual.jsonl')
    run('cargo','test','--offline','--locked','-p','exact-static-web','--lib','--',
        '--exact','event_oracle::harvest_web_events',cwd=tree)
    assert (work/'actual.jsonl').stat().st_size

if mode=='harvest':
    harvest()
    sys.exit()

def literal(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s.encode())+'"'

def cases(rows):
    tests = P('oracle/replay.lsrk').read_text()
    for i,(op,kind,window,flags,text) in enumerate(rows):
        assert op=='lower'
        tests+=f'''
pub fn test_web_events_{i}() -> bool:
	facets fuel
	return web_events_expect_lower(kind: {kind}, window: {window}, flags: {flags}, text: {literal(text)})
'''
    return tests

def stage():
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    for path in P('vendor/base').glob('*.lsrk'):
        shutil.copyfile(path,work/path.name)
    lines='\n'.join(p.read_text() for p in sorted(P('.').glob('*.lsrk'))).splitlines()
    return '\n'.join(sorted(lines,key=lambda line:not line.startswith('from "')))+'\n'

def check():
    report['rustc']=run('rustc','--version').strip()
    vectors=P('oracle/vectors.jsonl')
    body=stage()
    if mode=='bench':
        from bench import bench
        src=work/'webevents.lsrk'
        src.write_text(body)
        run(laser,'build',src,'--lean','--release','--emit-abi',work,'--static-lib',work/'libwebevents.a')
        return bench(work,P(env['RUST_TREE']),run)
    rows=list(map(json.loads,vectors.read_text().splitlines()))
    tests=cases(rows)
    if mode=="prepare":
        (work/"mutations.tests").write_text(tests)
        return
    src=work/'webevents.lsrk'
    replay=work/'replay.lsrk'
    src.write_text(body)
    replay.write_text(body+tests)
    args=[laser,'test',replay,'--json','--pilot-fuel','200000000']
    result=json.loads(run(*args))
    assert result['ok'] and result['passed']==tests.count('pub fn test_web_')
    report['rung2'].update(result,vectors=len(rows))
    print(result,flush=True)
    if mode=='test': return
    for target in ['native64','wasm32']:
        log=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert log['ok'] and log['lean_certify_ok']
        n=log['lean_approved_sites']
        report['rung1'][target]=dict(approved=n,residual=log['lean_total_sites']-n)
    run(laser,'build',src,'--lean','--release','--emit-abi',work,'--static-lib',work/'libwebevents.a')
    run(laser,'build',replay,'--lean','--release','--target=wasm32','-o',work/'replay.wasm')
    count=int(run('node','oracle/wasm.mjs',work/'replay.wasm'))
    assert count==result['passed']
    report['rung2']['wasm']=count
    refused=[]
    for before,after in [('if kind==0: return 3 ','if kind==0: return 1 ')]:
        assert body.count(before)==1
        replay.write_text(body.replace(before,after)+tests)
        mutant=json.loads(run(*args,fail=True))
        assert mutant['failed'] and not mutant['ok']
        refused.append(before)
    report['rung2']['refused']=refused
    if mode=='check':
        harvest()
        assert (work/'actual.jsonl').read_bytes()==vectors.read_bytes()
        report['rung2']['rust_reproduced']=True

try:
    check()
except Exception as e:
    report['error']=clean(str(e) or repr(e))
    raise
finally:
    if mode=='check':
        P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
