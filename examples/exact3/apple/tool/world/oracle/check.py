import json, os, platform, re, subprocess, sys, hashlib
from pathlib import Path

env=os.environ
work=Path(env['TMPDIR']).resolve()
laser=env['LASER']
mode=sys.argv[1:]
native=env.copy()
if 'AT_SDKROOT' in env:
    native['SDKROOT']=env['AT_SDKROOT']
def run(args,cwd=work,environment=env,fail=False):
    p=subprocess.run(args,cwd=cwd,env=environment,text=True,capture_output=True)
    if bool(p.returncode)!=fail:
        raise RuntimeError(p.stdout[-2500:]+p.stderr[-2500:])
    return p.stdout+p.stderr

def source():
    return '\n'.join(Path(x).read_text() for x in Path('order').read_text().splitlines())+'\n'

def lit(data):
    if isinstance(data,str): data=data.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in data)+'"'

def replay(rows):
    tests=''
    for i,row in enumerate(rows):
        op,x,y,*rest=row
        arg=str(x).lower() if isinstance(x,bool) else lit(x)
        body=f'return at_world_{op}({arg})=={str(y).lower()}'
        tests+=f'pub fn test_at_world_{i}() -> bool:\n\tfacets no_gc, fuel\n\t{body}\n\n'
    return tests

def compile_k(file,*extra):
    args=['build',file,'--release','--lean',*extra]
    result=run([laser,*args],environment=native)
    match=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',result)
    if not match: raise ValueError(result[:500])
    a,b=[int(x) for x in match.groups() if x]
    return dict(command='laser '+' '.join(args),approved=a,residual=b-a)

def test(program,n,mutant=False):
    (work/'test.lsrk').write_text(program)
    result=run([laser,'test','test.lsrk'],environment=native,fail=mutant)
    (work/'results.log').write_text(result)
    if mutant:
        if not re.search(r'FAIL|failed|Failure',result): raise ValueError(result[-900:])
    elif f'{n}/{n} passed' not in result or '3-arm parity' not in result: raise ValueError(result[-900:])
    print(result[-240:],flush=True)

def rust():
    root=Path(env['RUST_TREE']).resolve()
    args=['cargo','build','--release','--offline','--locked','-p','toml','-p','serde_json','--message-format=json']
    log=run(args,root)
    libs={}
    for line in log.splitlines():
        if not line.startswith('{'): continue
        entry=json.loads(line)
        for name in entry.get('filenames',[]):
            if name.endswith('.rlib'): libs[entry['target']['name']]=Path(name)
    if not (work/'build').exists(): (work/'build').symlink_to(root/'apple/tool/src/build')
    (work/'reference.rs').write_bytes(Path('oracle/reference.rs').read_bytes())
    cmd=['rustc','--edition=2021','-O','-Cpanic=abort','reference.rs']
    for lib in libs.values(): cmd+=["-L","dependency="+str(lib.parent)]
    for name in ['toml','serde_json']:
        cmd+=['-L','dependency='+str(libs[name].parent),'--extern',name+'='+str(libs[name])]
    run(cmd)
    return run(['./reference']),[' '.join(args),'rustc --edition=2021 -O -Cpanic=abort reference.rs (Cargo dependencies)','./reference']

def main():
    src=source()
    path=Path('oracle/vectors.jsonl')
    if mode==['replay']:
        rows=list(map(json.loads,path.read_text().splitlines()))
        return test(src+replay(rows),len(rows))
    (work/'world.lsrk').write_text(src)
    build=compile_k('world.lsrk','--static-lib','libworld.a','--emit-abi','abi')
    print(build,flush=True)
    if mode==['build']: return
    raw,commands=rust()
    (work/'actual.jsonl').write_text(raw)
    if raw!=path.read_text(): raise ValueError('reference differs from committed vectors')
    rows=list(map(json.loads,raw.splitlines()))
    tests=replay(rows)
    test(src+tests,len(rows))
    (work/'portable.lsrk').write_text(src+tests.replace('pub fn test_', '@export_abi\npub fn test_'))
    wasm=compile_k('portable.lsrk','--target=wasm32','-o','world.wasm')
    print(run(['node',Path('oracle/wasm.js').resolve(),'world.wasm',str(len(rows))]))
    mutations=[('>=13','>13'),('return ok','return false'),('return 3','return 0')]
    for a,b in mutations:
        assert a in src
        test(src.replace(a,b,1)+tests,len(rows),True)
    result=dict(compiler_pin=env['K_PIN'],compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
        exact3_pin=env['EXACT3_PIN'],host=platform.platform(),rustc=run(['rustc','--version']).strip(),
        rung1=[build,wasm],rung2=dict(commands=commands+['laser test test.lsrk','node oracle/wasm.js world.wasm','laser test test.lsrk for each mutant'],
        vectors=len(rows),passed_per_arm=len(rows),arms=['optimized','sanitized','Pilot','wasm32'],mutations=mutations),rung3=dict(claimed=False))
    Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
main()
