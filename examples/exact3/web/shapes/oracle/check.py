import sys, os, struct, re, subprocess, json, shutil, platform
from pathlib import Path
from collections import Counter

work=Path(os.environ['TMPDIR'])
laser=os.environ['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
vectors=Path('oracle/vectors.tsv')
src=work/'shapes.lsrk'
log={'commands':[]}
def run(*cmd, reject=False, **kw):
    log['commands'].append(' '.join(map(str,cmd)).replace(str(work),'$TMPDIR').replace(laser,'$LASER'))
    r=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,**kw)
    if bool(r.returncode)!=reject:
        print(r.stdout[-3500:])
        raise RuntimeError(str(cmd[0])+' unexpected status '+str(r.returncode))
    return r.stdout

def declare():
    code=(Path(os.environ['RUST_TREE'])/'web/src/shapes.rs').read_text()
    start=code.index('#[derive(Default)]\npub(crate) struct ViewFunctions')
    part=code[start:code.index('    pub fn constant(',start)]
    part+=code[code.index('    pub fn declare('):code.index('    pub fn declare_named(')]+'}\n'
    (work/'view.rs').write_text(part)
    shutil.copy('oracle/declare.rs',work)
    run('rustc','--edition=2021','-O',work/'declare.rs','-o',work/'declare')
    return run(work/'declare')

def assemble():
    for p in [Path('../types.lsrk'), *Path('vendor/base').glob('*.lsrk')]:
        shutil.copy(p,work)
    files=[Path('writer.lsrk')]+sorted(p for p in Path('.').glob('*.lsrk') if p.name!='writer.lsrk')
    src.write_text('\n'.join(p.read_text() for p in files))

def literal(b):
    return 'b"'+''.join('\\x%02x'%i for i in b)+'"'

def words(s):
    return literal(b''.join(struct.pack('<I',int(i)) for i in s.split(',') if i))

def replay():
    out=work/'replay.lsrk'
    body=[src.read_text(), Path('oracle/replay.lsrk').read_text()]
    counts=Counter()
    for i,line in enumerate(vectors.read_text().splitlines()):
        op,a,e,t,w=line.split('\t')
        counts[op]+=1
        body.append(f'pub fn test_web_shapes_{i}() -> bool:\n\tfacets fuel\n\treturn web_shapes_case(op: {op}, nums: {words(a)}, ends: {words(e)}, text: {literal(bytes.fromhex(t))}, want: {literal(bytes.fromhex(w))})\n')
    out.write_text('\n'.join(body))
    result=run(laser,'test',out,'--json','--pilot-fuel','200000000')
    log['tests']=json.loads(result)
    log['vectors']=counts
    print(result[:450],flush=True)
    return out

def build():
    for target in ['native64','wasm32']:
        args=['--static-lib',work/'libshapes.a','--emit-abi',work] if target=='native64' else ['--target=wasm32','-o',work/'shapes.wasm']
        result=run(laser,'build',src,'--release','--lean',*args)
        print(result[:240])
        a,b=map(int,re.search(r'(?:LEAN |^  )(\d+)/(\d+)(?: CheckIr sites approved by Lean|\)|,)',result,re.M).groups())
        log[target]=dict(approved=a,residual=b-a)
    log['wasm_vectors']=int(run('node','oracle/wasm.mjs',work/'shapes.wasm'))

def mutants(out):
    log['refused']=[]
    for before,after in [('b"\\nfunction j"','b"\\nfunction k"'), ('rest%10','rest%9'),('b"...each("','b"...wrong("'),('b"...("','b"...!"')]:
        s=out.read_text()
        assert before in s
        f=work/'seed.lsrk'
        f.write_text(s.replace(before,after,1))
        failure=run(laser,'test',f,'--json',reject=True)
        print(failure[:240])
        assert 'failed' in failure
        log['refused'].append(before)

assemble()
if mode=='replay':
    replay()
    sys.exit()
log.update(host=platform.platform(),rustc=run('rustc','--version').strip(),compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'])
if mode=='bench':
    declare()
    build()
    shutil.copy('oracle/bench.rs',work)
    shutil.copy('oracle/adapter/bridge.rs',work)
    run('rustc','--edition=2021','-O',work/'bench.rs','-L',work,'-lstatic=shapes','-o',work/'bench',env=dict(os.environ,BINDINGS=str(work/'shapes.rs')))
    from bench import benchmark
    benchmark(work/'bench',dict(compiler_pin=log['compiler'],rust_pin=log['exact3'],rustc=log['rustc']))
    sys.exit()
from overlay import suites,harvest
if mode not in ['fast','bench','stage','quick']:
    log['oracle']=suites(work,True,run)
    assert all(not x['exit'] and x['passed'] for x in log['oracle'].values())
rows,log['observed']=harvest(work)
actual=declare()+rows
if mode in ['capture','stage','quick']: vectors.write_text(actual)
assert actual==vectors.read_text()
build()
out=replay()
if mode=='quick': sys.exit()
mutants(out)
Path('evidence.json').write_text(json.dumps(log,indent=2)+'\n')
