import json, os, platform, shutil, subprocess, sys, re
from pathlib import Path as P
env = os.environ
work = P(env["TMPDIR"])
laser = env['LASER']
mode = sys.argv[1]
rust = P(env.get('RUST_TREE', ''))/'web/src'
report = dict(host=platform.platform(),compiler=env['K_PIN'],reference=env['EXACT3_PIN'],commands=[])
def run(*cmd):
    report['commands'].append(' '.join(map(str,cmd)).replace(str(work),'$TMPDIR').replace(laser,'$LASER'))
    r=subprocess.run(cmd,text=True,stdout=subprocess.PIPE)
    if r.returncode:
        print(r.stdout[-2000:])
        r.check_returncode()
    return r.stdout

def harvest():
    # The crate-private writer has no external dependencies. Compile its
    # verbatim source with the same include_str input as the pinned crate.
    ref=(rust/'delivery.rs').read_text()
    start=ref.index('fn relative_prefix')
    (work/'attach.rs').write_text(next(l for l in ref.splitlines() if l.startswith('const DELIVERY_JS'))+'\n'+ref[start:])
    shutil.copy(rust/'delivery.js',work)
    shutil.copy('oracle/harvest.rs',work)
    shutil.copy('oracle/local.rs',work)
    for name in ['local_delivery.rs','mutation.js']: shutil.copy(rust/name,work)
    report['rustc']=run('rustc','--version').strip()
    run('rustc','--edition=2021','-O',work/'harvest.rs','-o',work/'harvest')
    data=run(work/'harvest')
    if mode=='record':
        P('oracle/vectors').write_text(data)
    assert data==P('oracle/vectors').read_text(), 'Rust vectors differ'

def literal(x):
    return 'b"'+''.join('\\x'+x[i:i+2] for i in range(0,len(x),2))+'"'

def tests():
    rows=P('oracle/vectors').read_text().splitlines()
    report['vectors']=len(rows)
    for i,line in enumerate(rows):
        kind,*args=line.split(' ')
        if kind=='local':
            a,c=map(literal,args)
            yield f'''pub fn test_web_output_{i}() -> bool:
\tvar dst: FixedArray[u8,128]=fixed_new()
\tlet n=web_local_delivery_check(script: {a}, edit dst: dst.as_mut_slice())
\treturn n=={len(args[-1])//2} and dst.as_slice().eq_at(0,{c})
'''
            continue
        a,b,c=map(literal,args)
        yield f'''pub fn test_web_output_{i}() -> bool:
\tvar dst: FixedArray[u8,256]=fixed_new()
\tlet n=web_delivery_attach_prepared(name: {a}, data: {b}, edit dst: dst.as_mut_slice())
\treturn n=={len(args[-1])//2} and dst.as_slice().eq_at(0,{c})
'''

def stage():
    for p in P('vendor/base').glob('*.lsrk'):
        if mode!='replay':
            assert p.read_bytes()==(P('../../base/snapshot/006')/p.name).read_bytes()
            print(p.name,'006')
        shutil.copy(p,work)
    if mode!='replay': shutil.copy('../types.lsrk',work)
    src='\n'.join(p.read_text() for p in sorted(P('.').glob('*.lsrk')))
    (work/'output.lsrk').write_text(src)
    (work/'replay.lsrk').write_text(src+'\n'+'\n'.join(tests()))

if mode!='replay': harvest()
stage()
r=json.loads(run(laser,'test',work/'replay.lsrk','--json'))
print(str(r)[:450])
assert r['ok']
report['test']=r
if mode!='replay':
    for target in ['native64','wasm32']:
        args=['--static-lib',work/'liboutput.a','--emit-abi',work] if target=='native64' else ['--target=wasm32','-o',work/'output.wasm']
        log=run(laser,'build',work/'output.lsrk','--lean','--release',*args)
        print(log[-400:])
        a,t=map(int,re.search(r'(?:LEAN |^  )(\d+)/(\d+)(?: CheckIr sites approved by Lean|\)|,)',log,re.M).groups())
        report[target]=dict(approved=a,residual=t-a)
    P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
if mode=='bench':
    from bench import benchmark
    benchmark(run,work,report)
