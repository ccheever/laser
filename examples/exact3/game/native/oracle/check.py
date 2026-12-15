import hashlib,json,os,platform,re,subprocess,sys,tempfile
from pathlib import Path as P
from reference import metrics,codecs
from replay import program,joined

env=os.environ
laser=env['LASER']
target=P(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True,exist_ok=True)
tmp=tempfile.TemporaryDirectory(dir=target,prefix='native_')
work=P(tmp.name)
env['TMPDIR']=str(work)
files=P('modules').read_text().split()
def run(*args,fail=False,cwd=None):
    args=list(map(str,args))
    desc=' '.join(args).replace(laser,'$LASER').replace(str(work),'$WORK')
    if env.get('RUST_TREE'): desc=desc.replace(env['RUST_TREE'],'$RUST_TREE')
    commands.append(desc)
    r=subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,cwd=cwd)
    if fail:
        if r.returncode and 'FAIL test_gn_' in r.stdout: return r.stdout
    elif not r.returncode: return r.stdout
    raise RuntimeError(desc+'\n'+r.stdout)

commands=[]
if 'replay' in sys.argv:
    src=work/'test.lsrk'
    src.write_text(program(sys.argv[2:] or files))
    print(run(laser,'test',src))
    sys.exit()
rust=P(env['RUST_TREE']).resolve()/'game/native/src'
def vectors(name,code,extra=()):
    path=work/(name+'.rs')
    path.write_text(code)
    exe=work/name
    run('rustc','--edition=2021','-C','overflow-checks=yes',path,'-o',exe,*extra)
    data=subprocess.check_output([exe],stderr=subprocess.PIPE,text=True)
    commands.append('$WORK/'+name)
    if name=='codecs':
        for f in ('png','envelope'):
            p=P('oracle',f+'.txt')
            subset=''.join(line for line in data.splitlines(True) if line.startswith('png ')==(f=='png'))
            if 'record' in sys.argv: p.write_text(subset)
            assert p.read_text()==subset,f
        return len(data.splitlines())
    p=P('oracle',name+'.txt')
    if 'record' in sys.argv: p.write_text(data)
    assert p.read_text()==data,name
    return len(data.splitlines())
if 'record' in sys.argv:
    print(vectors('metrics',metrics(rust)))
    print(vectors('codecs',codecs(rust)))
    sys.exit()
source=joined(files)
k=work/'native.lsrk'
k.write_text(source)
run(laser,'verify',k,'--lean','--json')
b=json.loads(run(laser,'build',k,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'libgn.a','--json'))
assert b['verification_mode']=='lean4'
run(laser,'build',k,'--release','--lean','--target=wasm32','-o',work/'native.wasm')
proof=dict(compiler=env['K_PIN'],exact3=env.get('EXACT3_PIN') or (P(env['KPORT'])/'exact3-pin').read_text().strip(),
           rustc=run('rustc','--version').strip(),host=platform.platform(),
           binary=hashlib.sha256(P(laser).read_bytes()).hexdigest(),
           rung1=dict(commands=commands.copy(),approved=b['lean_approved'],residual=b['lean_total']-b['lean_approved'],
           functions=len(b['portable_k']['functions']),ir=b['ir_hash'],source=hashlib.sha256(source.encode()).hexdigest()))
print(proof['rung1'],flush=True)
commands.clear()
binding=work/'libnative.rlib'
def bindings():
    run('rustc','--crate-name','native','--crate-type','rlib','--edition=2021','-O',
        work/'abi/native.rs','-L',work,'-lstatic=gn','-o',binding)
if 'bench' in sys.argv:
    bindings()
    (work/'bench.rs').write_text(metrics(rust,bench=True))
    run('rustc','--edition=2021','-O','-Coverflow-checks=yes',work/'bench.rs','--extern','native='+str(binding),'-o',work/'bench')
    print(run(work/'bench'),end='')
    sys.exit()
counts={'metrics':vectors('metrics',metrics(rust)), 'codecs':vectors('codecs',codecs(rust))}
bindings()
stress=codecs(rust).split('fn main()')[0]+P('oracle/stress.rs').read_text()
(work/'stress.rs').write_text(stress)
run('rustc','--edition=2021','-O','-Coverflow-checks=yes',work/'stress.rs','--extern','native='+str(binding),'-o',work/'stress')
proof['stress']=run(work/'stress').strip()
suite=work/'replay.lsrk'
suite.write_text(program(files))
report=run(laser,'test',suite)
print(report,flush=True)
passed,total=map(int,re.search(r'(\d+)/(\d+) passed',report).groups())
assert passed==total and total>=sum(counts.values())
mutations=[
 ('png','if flipped:', 'if not flipped:'),
 ('envelope','save>room','save>=room'),
 ('metrics','r==255 and g==255','r==254 and g==255'),
 ('metrics','>=threshold','>threshold'),
 ('metrics','if x<half','if x<=half'),
]
for i,(name,old,new) in enumerate(mutations):
    bad=work/f'mutant{i}.lsrk'
    src=program([name])
    assert old in src
    bad.write_text(src.replace(old,new,1))
    run(laser,'test',bad,fail=True)
proof['rung2']=dict(commands=commands.copy(),vectors=counts,tests=total,arms=3,
                    mutations_refused=len(mutations),reference='Original pinned function bodies in isolation')
proof['rung3']=None
P('evidence.json').write_text(json.dumps(proof,indent=2)+'\n')
