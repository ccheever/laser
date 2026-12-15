"""Regenerate vectors from Rust and replay the committed cases against K."""
from pathlib import Path
import collections, hashlib, json, os, platform, re, shutil, subprocess, sys

if not __debug__:
    sys.exit('Python assertion checks must be enabled')
oracle = Path(__file__).resolve().parent
src = oracle.parent
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'sites'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
env['CARGO_PROFILE_TEST_DEBUG'] = '0'
laser = shutil.which(env['LASER'])
if not laser: sys.exit('LASER is missing')
def pin(name, variable):
    if variable in env:
        return env[variable]
    return (Path(env['KPORT'])/(name+'-pin')).read_text().strip()
def compiler_hash():
    return hashlib.sha256(Path(laser).read_bytes()).hexdigest()
start_hash=compiler_hash()

sys.path.insert(0, str(src.parent/'oracle'))
from join import library
sys.path.pop(0)

def run(name, *args, cwd=work, refusal=False):
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (work/(name+'.log')).write_text(p.stdout)
    if refusal:
        assert p.returncode and 'FAIL test_cl_' in p.stdout, p.stdout[-1200:]
    elif p.returncode:
        sys.exit(name+' failed\n'+p.stdout[-3500:])
    return p.stdout

def check_base():
    vendor = src.parent/'vendor/base'
    snapshots = src.parents[2]/'base/snapshot'
    newest = max(p for p in snapshots.iterdir() if p.is_dir() and p.name.isdigit())
    checked = {}
    for path in sorted(vendor.rglob('*.lsrk')):
        key = path.relative_to(vendor)
        if path.read_bytes() != (newest/key).read_bytes():
            sys.exit(f'{key} differs from base snapshot {newest.name}')
        checked[str(key)] = newest.name
        print(f'base/{key} matches snapshot {newest.name}',flush=True)
    assert checked
    return checked

def binding_scale():
    args = ['rustc','--edition=2024','-O',oracle/'scale.rs','--extern',
            'cl_ffi=libcl_ffi.rlib','-L','.','-o','scale']
    run('scale_build',*args)
    result = run('scale','./scale')
    print(result,flush=True)
    sizes = {n:float(us) for n,us in re.findall(r'BINDINGS (\d+) median_us ([\d.]+)',result)}
    assert len(sizes)==2
    return dict(command='rustc --edition=2024 -O oracle/scale.rs --extern cl_ffi=libcl_ffi.rlib -L . -o scale && ./scale',
                median_cpu_us=sizes, maximum_per_row_ratio=2.5)

def sampled_edits(work,parts):
    import csv
    results={}
    for part in parts:
        with (work/(part+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==8
        counts=collections.Counter(r['result'] for r in rows)
        results[part]=dict(refused=counts['refused'],survived=counts['SURVIVED'])
    return dict(command='python3 -B oracle/mutate.py',seed=1243,maximum_per_file=8,
                results=results,explanations='mutation-survivors.tsv')

def harvest(generated=False):
    tree = Path(env['RUST_TREE']).resolve()
    copy = work/'reference'
    if copy.exists(): shutil.rmtree(copy)
    shutil.copytree(tree, copy, dirs_exist_ok=True, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    lower = copy/'contract/lower/src'
    add_vectors(lower,generated)
    raw = run('reference', *cargo, cwd=copy)
    return ''.join(line+'\n' for line in re.findall(r'VECTOR (.*)', raw))

def add_vectors(lower,generated=False):
    tests = (lower/'sites/region_tests.rs').read_text()
    fixtures = re.findall(r'const \w+: &str = r#".*?"#;', tests, re.S)
    assert len(fixtures)==2
    root = re.search(r'const ROOT: &str = .*?;', (lower/'selection.rs').read_text()).group()
    shutil.copyfile(oracle/'adapter/projection.rs',lower/'sites_projection.rs')
    (lower/'selection_vectors.rs').write_text(root+'\n'+(oracle/'selection_vectors.rs').read_text())
    (lower/'sites_vectors.rs').write_text('\n'.join(fixtures)+'\n#[path="selection_vectors.rs"] mod selection_vectors;\n'+(oracle/'vectors.rs').read_text())
    if generated:
        with (lower/'selection_vectors.rs').open('a') as f:
            f.write('\n'+(oracle/'generated.rs').read_text())
    with (lower/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod sites_vectors;\n#[cfg(test)] mod sites_projection;\n')

def replay(data):
    groups = collections.defaultdict(list)
    for line in data.splitlines():
        tag, call = line.split(' ',1)
        groups[tag].append('  if not ('+call+'): return false\n')
    code = (oracle/'replay.lsrk').read_text()
    for tag, rows in groups.items():
        for i in range(0,len(rows),8):
            code += f'\npub fn test_cl_sites_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            code += ''.join(rows[i:i+8])+'  return true\n'
    return code, {k:len(v) for k,v in groups.items()}

cargo = 'cargo test --locked --offline -p contract-lower --lib sites_vectors:: -- --nocapture --test-threads=1'.split()
vectors = oracle/'vectors.txt'
if sys.argv[1:] not in ([],['core'],['bench'],['join'],['harvest'],['replay'],['mutations']):
    sys.exit('usage: check.sh [core|bench|join|harvest|replay|mutations]')
base = check_base()
if sys.argv[1:] == ['harvest']:
    (work/'vectors.txt').write_text(harvest())
    sys.exit(0)
data = '' if sys.argv[1:] == ['bench'] else vectors.read_text()
parts = (src/'sources.txt').read_text().splitlines()
source = library()+'\n'+'\n'.join((src/p).read_text() for p in parts)
tests, counts = replay(data)
def parity(body, name, refusal=False):
    (work/(name+'.lsrk')).write_text(body+tests)
    return run(name,laser,'test',name+'.lsrk',refusal=refusal)
if sys.argv[1:] == ['bench']:
    from bench import measure
    (work/'sites.lsrk').write_text(source)
    run('native',laser,'build','sites.lsrk','--release','--lean','--static-lib','libsites.a','--emit-abi','abi')
    measure(run,work,oracle)
    sys.exit(0)
if sys.argv[1:] in (['join'],['mutations']):
    (work/'sites.lsrk').write_text(source)
    (work/'parity.lsrk').write_text(source+tests)
    if sys.argv[1:]==['mutations']:
        print(run('kmutate',sys.executable,'-B',oracle/'mutate.py'))
    sys.exit(0)
log = parity(source,'parity')
print(log,flush=True)
passed,total = map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
assert passed==total>0 and '3-arm parity' in log
(work/'sites.lsrk').write_text(source)
verify = run('verify',laser,'verify','sites.lsrk','--lean')
approved,all_sites=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
build = 'build sites.lsrk --release --lean --static-lib libsites.a --emit-abi abi'.split()
run('native',laser,*build)
from faults import variants, FAULTS
body='\n'.join((src/p).read_text() for p in parts)
edits=list(variants(body,tests))
(work/'faults.lsrk').write_text(source+tests+'\n'+'\n'.join(code for _,code in edits))
failure=run('faults',laser,'test','faults.lsrk',refusal=True)
missing=[fault for (prefix,_),fault in zip(edits,FAULTS) if 'FAIL '+prefix not in failure]
assert not missing,missing
assert not re.search('FAIL test_cl_sites_(?!fault)',failure)
print(len(edits),'seeded mutations refused',flush=True)
suite = (source+tests).replace('pub fn test_cl_sites_', '@export_abi\npub fn test_cl_sites_')
(work/'suite.lsrk').write_text(suite)
names = re.findall(r'^pub fn (test_cl_sites_\w+)\(',suite,re.M)
assert len(names)==passed
wasm = ['build','suite.lsrk','--target=wasm32','--release','--lean']
for name in names:
    wasm.extend(['--wasm-export','laser_'+name])
run('wasm',laser,*wasm)
print(run('wasm_test','node',oracle/'wasm.js',str(total)),flush=True)
if sys.argv[1:]==['replay']:
    sys.exit(0)
if not sys.argv[1:]:
    print(run('kmutate',sys.executable,'-B',oracle/'mutate.py'),flush=True)
from adapter.run import integrate
from adapter.probe import prepare,check_calls
entries=prepare(work,run)
scale=binding_scale()
fresh=harvest(generated=True)
assert fresh==data, 'reference vectors changed, inspect reference.log'
raw=(work/'reference.log').read_text()
text_count,written,bad=map(int,re.search(r'GENERATED text (\d+) written (\d+) invalid (\d+)',raw).groups())
arm_count,accepted=map(int,re.search(r'GENERATED arms (\d+) accepted (\d+)',raw).groups())
assert min(text_count,arm_count)>=1_000_000
generated=dict(seed=1243,origin_and_declaration_cases=text_count,written=written,
               invalid_utf8=bad,bytecode_cases=arm_count,accepted=accepted)
print('generated',generated,flush=True)
results=integrate(work,run)
observed=check_calls(work,run,entries,data,add_vectors)
assert compiler_hash()==start_hash, 'compiler changed during this run'

ev=dict(host=platform.platform(), rust=run('rust','rustc','--version').strip(),
        pins=dict(exact3=pin('exact3','EXACT3_PIN'),compiler=pin('compiler','K_PIN')),
        laser_sha256=start_hash,base=base,
        source_sha256=hashlib.sha256(source.encode()).hexdigest(),
        rung1=dict(commands=['laser verify sites.lsrk --lean','laser '+' '.join(build)],
                   approved=approved,residual=all_sites-approved),
        rung2=dict(commands=[' '.join(cargo),'laser test parity.lsrk','laser test faults.lsrk'],
                   wasm_tests=total,wasm_commands=['laser '+' '.join(wasm),'node oracle/wasm.js '+str(total)],tests=passed,vectors=counts,mutations_refused=len(edits)))
if not sys.argv[1:]:
    ev['rung2']['kmutate']=sampled_edits(work,parts)
ev['rung2']['generated']=generated
ev['rung2']['binding_scale']=scale
ev['rung3']=dict(probes=observed,adapter='oracle/adapter/run.py', suites=results,
                 tests=sum(s['passed'] for s in results.values()))
report=json.dumps(ev,indent=2)+'\n'
(work/'evidence.json').write_text(report)
# The aggregate check removes this file in its own temporary staging tree.
if not (src/'evidence.json').exists():
    with (src/'evidence.json').open('x') as out:
        out.write(report)
print(json.dumps(ev,indent=2))
