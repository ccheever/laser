"""Harvest from the pinned crate, compare stored answers and exercise K."""
from pathlib import Path
import hashlib, json, os, platform, re, shutil, struct, subprocess, sys

here = Path(__file__).resolve().parent
src = here.parent
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'anatomy'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
commands = []
def run(*args, cwd=work, log=None, negative=False):
    args = list(map(str,args))
    commands.append(' '.join(args).replace(str(src),'.').replace(laser,'laser')
                    .replace(str(work),'$WORK').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'))
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if log:
        (work/log).write_text(p.stdout)
    if negative:
        if not p.returncode or 'FAIL test_cl_anatomy_' not in p.stdout:
            sys.exit('mutation failed to produce a mismatch\n'+p.stdout[-1000:])
    elif p.returncode:
        sys.exit(commands[-1]+'\n'+p.stdout[-2000:])
    return p.stdout

def literal(data):
    if isinstance(data,list):
        data = struct.pack('<'+'I'*len(data),*data)
    return 'b"' + ''.join('\\x%02x'%b for b in data) + '"'

def replay(raw):
    tests = (here/'replay.lsrk').read_text()
    for index,line in enumerate(raw.splitlines()):
        kind,*xs = line.split('\t')
        if kind=='reach':
            rows,edges,name,want=map(json.loads,xs)
            body=f'cl_anatomy_test_reach(rows: {literal(rows)}, edges: {literal(edges)}, name: {name}, want: {literal(want)})'
        else:
            raise ValueError(kind)
        tests+=f'\npub fn test_cl_anatomy_{kind}_{index}() -> bool:\n  facets no_gc, fuel\n  return {body}\n'
    return tests

def harvest(bench):
    tree = Path(env['RUST_TREE']).resolve()
    cargo = run('cargo','build','--offline','--locked','--release','-p','contract-lower',
                '--message-format=json',cwd=tree,log='cargo.log')
    libs={}
    for line in cargo.splitlines():
        if not line.startswith('{'): continue
        obj=json.loads(line)
        if obj['reason']!='compiler-artifact': continue
        for path in obj['filenames']:
            if path.endswith('.rlib'): libs[obj['target']['name']]=Path(path)
    rust=['rustc','--edition=2024','-O',here/'vectors.rs','-o','vectors']
    for name in ['contract_lower','exact_forma']:
        rust+=['--extern',name+'='+str(libs[name])]
    for base in sorted(set(p.parent for p in libs.values())):
        rust+=['-L','dependency='+str(base)]
    if bench:
        run('rustc','--crate-name','bindings','--crate-type=rlib','abi/anatomy.rs','-O','-L','.','-l','static=anatomy')
        rust+=['--cfg','bench_run','--extern','bindings=libbindings.rlib','-L','.']
    run(*rust)
    if bench:
        print(run(sys.executable,'-c',"""import resource,subprocess,sys
p=subprocess.run(['./vectors'],capture_output=True,text=True,check=True)
print('workload,calls,rust_ns,k_ns')
print('\\n'.join(x for x in p.stdout.splitlines() if x.startswith('reach16,')))
print('combined_peak_rss_KiB',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss//(1024 if sys.platform=='darwin' else 1))"""))
        sys.exit(0)
    return run('./vectors',log='harvest.tsv')

def digest(data):
    return hashlib.sha256(data).hexdigest()

def main():
    prod='\n'.join((src/f).read_text() for f in (src/'sources.txt').read_text().split())
    (work/'anatomy.lsrk').write_text(prod)
    verify=run(laser,'verify','anatomy.lsrk','--lean',log='verify.log')
    approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
    run(laser,'build','anatomy.lsrk','--release','--lean','--static-lib','libanatomy.a','--emit-abi','abi',log='native.log')
    print('Lean',approved,total,flush=True)
    table=here/'vectors.tsv'
    if sys.argv[1:]==['replay']:
        raw=table.read_text()
    else:
        raw=harvest(sys.argv[1:]==['bench'])
        if sys.argv[1:]==['harvest']:
            sys.exit(0)
        if raw!=table.read_text(): sys.exit('Rust vectors changed. See harvest.tsv')
    tests=replay(raw)
    names=re.findall(r'^pub fn (test_cl_anatomy_\w+)',tests,re.M)
    (work/'parity.lsrk').write_text(prod+tests)
    result=run(laser,'test','parity.lsrk',log='parity.log')
    print(result[-250:],flush=True)
    if not names or f'{len(names)}/{len(names)} passed' not in result: sys.exit('test count mismatch')
    if sys.argv[1:]==['replay']: return
    suite=prod+tests.replace('pub fn test_', '@export_abi\npub fn test_')
    (work/'suite.lsrk').write_text(suite)
    flags=[v for name in names for v in ('--wasm-export','laser_'+name)]
    run(laser,'build','suite.lsrk','--release','--lean','--target=wasm32',*flags,log='wasm.log')
    print(run('node',here/'wasm.js',len(names)),flush=True)
    faults=[('if seen: continue','if not seen: continue'),('if child==name: continue','if child!=name: continue')]
    for i,(old,new) in enumerate(faults):
        if prod.count(old)!=1: sys.exit(old)
        (work/'fault.lsrk').write_text(prod.replace(old,new)+tests)
        run(laser,'test','fault.lsrk',negative=True,log=f'fault{i}.log')
    evidence=dict(exact3=env['EXACT3_PIN'],compiler=env['K_PIN'],host=platform.platform(),
        rustc=run('rustc','--version').strip(),source_sha256=digest(prod.encode()),
        compiler_sha256=digest(Path(laser).read_bytes()),vectors_sha256=digest(raw.encode()),
        rung1=dict(approved=approved,residual=total-approved),rung2=dict(vectors=len(raw.splitlines()),
        passed=len(names),wasm=len(names),refused=len(faults)),commands=commands)
    (src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if __name__=='__main__': main()
