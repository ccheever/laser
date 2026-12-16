import os, json, shutil, subprocess, sys, tempfile, platform, re
from pathlib import Path

root = Path.cwd()
laser = os.environ['LASER']
target = Path(os.environ['CARGO_TARGET_DIR'])
work = target/'policy'
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
tree = Path(os.environ.get('RUST_TREE','')).resolve()
if mode=='fault':
    work = Path(tempfile.mkdtemp())
os.environ['POLICY_BUILD'] = str(work)

def run(cmd, cwd=work, fail=False, env=None):
    p = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True, env=env)
    if bool(p.returncode)!=fail:
        print(p.stdout[-3000:], p.stderr[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

def stage():
    shutil.copy('../types.lsrk',work)
    source = '\n'.join(Path(n).read_text() for n in Path('order').read_text().splitlines())
    (work/'policy.lsrk').write_text(source)
    return source

def build():
    result={}
    for name,args in [('native',['--emit-abi','abi','--static-lib','libpolicy.a']),
                      ('wasm32',['--target=wasm32','-o','policy.wasm'])]:
        cmd=[laser,'build','policy.lsrk','--release','--lean','--json',*args]
        val=json.loads(run(cmd))
        assert val['ok'] and val['verification_mode']=='lean4'
        result[name]=dict(command='laser '+' '.join(cmd[1:]),approved=val['lean_approved'],
                          residual=val['lean_total']-val['lean_approved'])
    return result

def rows():
    cmd=['cargo','build','--offline','--locked','--release','-p','exact-loop','--lib','--message-format=json']
    lines=run(cmd,tree)
    libs={}
    for row in map(json.loads,lines.splitlines()):
        for f in row.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')): libs[row['target']['name']]=Path(f)
    run(['rustc','--edition=2021','-O','-Cpanic=abort',root/'oracle/rows.rs','--extern','exact_loop='+str(libs['exact_loop']),
         *['-Ldependency='+str(d) for d in set(p.parent for p in libs.values())],'-L.','-lstatic=policy'])
    data=run(['./rows',mode])
    if mode=='bench':
        print(data)
        Path('oracle/bench.csv').write_text(data)
        sys.exit()
    compare('rows',data)
    return ' '.join(cmd)

def compare(name,data):
    f=Path('oracle',name)
    if mode=='capture': f.write_text(data)
    assert f.read_text()==data,name

def literal(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in s.encode())+'"'

def replay():
    pool,paths,*cases=Path('oracle/rows').read_text().splitlines()
    words=json.loads(paths)
    lines=['pub fn test_lo_policy_lookup() -> bool:', '\tfacets no_gc, fuel',
           f'\tvar v: FixedArray[u64,{len(words)}]=fixed_new()',f'\tlet pool={literal(pool)}']
    for i,x in enumerate(words): lines.append(f'\tv[{i}]={x}')
    for row in cases:
        answer,s=row.split('\t')
        lines.append(f'\tif lo_policy_row(paths: v.as_slice(), text: pool, path: {literal(s)})!={answer}: return false')
    return '\n'.join(lines+['\treturn true',''])

def test(source,fail=False):
    (work/'replay.lsrk').write_text(source+'\n'+replay())
    result=json.loads(run([laser,'test','replay.lsrk','--json'],fail=fail))
    if fail: assert result['failed']>0
    else: assert result['ok'] and result['passed'] and len(result['arms'])==3
    return result['passed']

source=stage()
if mode=='fault':
    test(source)
    sys.exit()
ev=dict(host=platform.platform(),laser=run([laser,'--version']).strip(),
        rustc=run(['rustc','--version']).strip(), exact3=os.environ.get('EXACT3_PIN') or run(['git','rev-parse','HEAD'],tree).strip())
assert os.environ['K_PIN'] in ev['laser'] and ev['rustc'].startswith('rustc 1.100.1 ')
ev['lean']=build()
ev['oracle']=rows()
ev['tests']=test(source)
ev['command']='laser test replay.lsrk --json'
ev['queries']=len(Path('oracle/rows').read_text().splitlines())-2
test(source.replace('path[s.count]!=47','path[s.count]==47'),True)
ev['refused']=['directory boundary']
Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
print(ev)
