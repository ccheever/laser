"""Regenerate oracle answers on the pinned sources, then check the joined library."""
import ast, collections, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from join import root, body, joined

env = os.environ
oracle = root / 'oracle'
tree = Path(env['RUST_TREE']).resolve()
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'transforms'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
cargo = ['cargo','test','--offline','--locked','-p','contract-lower']
def run(cmd, name, cwd=work, fail=False):
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (work / (name+'.log')).write_text(p.stdout)
    if bool(p.returncode) != fail:
        print(p.stdout[-3500:])
        sys.exit(f'{name} returned {p.returncode}')
    return p.stdout

def harvest():
    ref = work / 'reference'
    if ref.exists():
        shutil.rmtree(ref)
    shutil.copytree(tree, ref, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    src = ref / 'contract/lower/src'
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod vectors;\n')
    shutil.copyfile(oracle/'vectors.rs',src/'vectors.rs')
    tests = (src/'native.rs').read_text().split('fn the_admission_is_lowercase_pcen')[1]
    (src/'inputs.rs').write_text('['+','.join(re.findall(r'"[^"]*"',tests))+']')
    env['TRANSFORM_VECTORS'] = str(work/'vectors.tsv')
    run(cargo+['--lib','vectors::harvest_transforms'],'reference',ref)
    return (work/'vectors.tsv').read_text()

def lit(x):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(x))+'"'

def replay(raw):
    cases=collections.defaultdict(list)
    for line in raw.splitlines():
        tag,*a=line.split('\t')
        if tag=='tag':
            test=f'cl_is_module_tag({lit(a[0])})=={a[1]}'
        else:
            raise ValueError(line)
        cases[tag].append('  if not ('+test+'): return false\n')
    tests=''
    for tag,group in cases.items():
        for i in range(0,len(group),12):
            tests+=f'\npub fn test_cl_transforms_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            tests+=''.join(group[i:i+12])+'  return true\n'
    return tests,{k:len(v) for k,v in cases.items()}

def main():
    source = joined()
    (work/'transforms.lsrk').write_text(source)
    raw = harvest()
    if sys.argv[1:]==['record']:
        (oracle/'vectors.tsv').write_text(raw)
    assert raw==(oracle/'vectors.tsv').read_text(), 'Rust answers drifted'
    tests,counts = replay(raw)
    build = ['build','transforms.lsrk','--release','--lean','--static-lib','libtransforms.a','--emit-abi','abi']
    native = run([laser,*build],'build')
    approved,sites = map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',native).groups())
    (work/'suite.lsrk').write_text(source+tests)
    parity = run([laser,'test','suite.lsrk'],'parity')
    passed,total=map(int,re.search(r'(\d+)/(\d+) passed',parity).groups())
    assert passed==total and total>0 and '3-arm parity' in parity
    print(counts,parity[-200:],flush=True)
    mutations=[('initial or not joined','initial or joined')]
    for i,(before,after) in enumerate(mutations):
        assert body().count(before)==1
        (work/'fault.lsrk').write_text(source.replace(before,after)+tests)
        log=run([laser,'test','fault.lsrk'],f'fault{i}',fail=True)
        assert 'FAIL test_cl_transforms_' in log
    suite=tests.replace('pub fn test_', '@export_abi\npub fn test_')
    (work/'wasm.lsrk').write_text(source+suite)
    exports=re.findall(r'pub fn (test_cl_\w+)',suite)
    run([laser,'build','wasm.lsrk','--release','--lean','--target=wasm32',
         *[x for f in exports for x in ('--wasm-export','laser_'+f)]],'wasm')
    run(['node',oracle/'wasm.js',str(total)],'node')
    port=Path(env['KPORT'])
    ev=dict(pins={k:(port/(k+'-pin')).read_text().strip() for k in ('compiler','exact3')},
            compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
            rust=run(['rustc','--version'],'rust',tree).strip(),host=platform.platform(),
            joined_sha256=hashlib.sha256(source.encode()).hexdigest(),
            vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),
            rung1=dict(commands=['laser '+' '.join(build),'laser build wasm.lsrk --release --lean --target=wasm32 --wasm-export laser_test_cl_transforms_*'],
                       approved=approved,residual=sites-approved),
            rung2=dict(commands=[' '.join(cargo)+' --lib vectors::harvest_transforms','laser test suite.lsrk','laser test fault.lsrk','node oracle/wasm.js '+str(total)],
                       cases=counts,passed=passed,wasm=total,mutations_refused=len(mutations)))
    (root/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')

if __name__=='__main__':
    main()
