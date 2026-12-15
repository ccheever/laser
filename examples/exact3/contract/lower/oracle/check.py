"""Rebuild in scratch. Prior evidence is never read by the checks."""
from pathlib import Path
import collections, csv, hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile

src = Path(__file__).resolve().parent.parent
oracle = src / 'oracle'
env = os.environ
tree = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix='lower.', dir=target))
env['TMPDIR'] = str(work)
env['K_ABI'] = str(work / 'abi')
laser = env['LASER']
bench = sys.argv[1:] == ['bench']
if not bench and sys.argv[1:]:
    sys.exit('usage: ./check.sh [bench]')
print('scratch', work, flush=True)
pins = dict(exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
            laser='dc92ac9bdf9c69cb80b57c2959c232341494323a')
if 'KPORT' in env:
    for key, name in [('laser', 'compiler-pin'), ('exact3', 'exact3-pin')]:
        assert (Path(env['KPORT']) / name).read_text().strip() == pins[key]
def run(*args, cwd=work, log='command', success=True):
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (work / (log + '.log')).write_text(p.stdout)
    if success and p.returncode:
        print(p.stdout[-4000:])
        sys.exit(f'{log} failed ({p.returncode})')
    return p

def driver(name, *extra):
    shutil.copyfile(oracle / (name+'.rs'), work / (name+'.rs'))
    run('rustc', '--edition=2024', '-O', '-C', 'panic=abort', work/(name+'.rs'),
        *deps, *extra, '-o', work/name, cwd=tree, log=name+'_compile')

cargo = ['cargo', 'build', '--offline', '--locked', '--release', '-p', 'contract-lower',
         '-p', 'contract-syntax', '-p', 'exact-kernel-style']
run(*cargo, cwd=tree, log='reference')
deps = []
for d in [target / 'release/deps', *sorted(target.glob('release/build/*/*/out'))]:
    if d.is_dir():
        deps.extend(['-L', f'dependency={d}'])
for name in ['contract_lower', 'contract_syntax', 'exact_kernel_style']:
    deps.extend(['--extern', f'{name}={target}/release/lib{name}.rlib'])

names = ['identity', 'operand']
for name in names:
    shutil.copyfile(src/'foundation'/f'{name}.lsrk', work/f'{name}.lsrk')
shutil.copyfile(src/'types.lsrk', work/'types.lsrk')
# Native record import is checked independently of the single-module wasm build.
run(laser, 'build', 'operand.lsrk', '--release', '--lean', '--static-lib', 'liboperand.a', log='import')
def joined(p):
    return ''.join(line for line in p.read_text().splitlines(True) if not line.startswith('from '))
source = '\n'.join(joined(work/(n+'.lsrk')) for n in ['types', *names])
(work/'lower.lsrk').write_text(source)
verify = run(laser,'verify','lower.lsrk','--lean',log='lean').stdout
approved, sites = map(int, re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
print('Lean', approved, '/', sites, flush=True)
run(laser,'build','lower.lsrk','--release','--lean','--static-lib','liblower.a',
    '--emit-abi','abi',log='native')
if bench:
    driver('bench', '-L', work, '-l', 'static=lower')
    print(run('/usr/bin/time','-f','peak_rss_kib=%M','./bench',log='bench').stdout)
    sys.exit(0)

shutil.copyfile(tree/'contract/lower/src/error.rs', work/'error.rs')
driver('vectors')
raw = run('./vectors', log='vectors').stdout
cases = collections.defaultdict(list)
for row in csv.reader(raw.splitlines(), delimiter='\t'):
    tag, *args = row
    if tag == 'identity':
        test = f'cl_compiler_identity()=={args[0]}'
    elif tag == 'operand':
        w, n, status, value = args
        test = f'cl_operand(n: {n}, width: {w}, edit result: buf.as_mut_slice())=={status} and buf[0]=={value}'
    elif tag == 'local':
        before, at, after = map(int,args)
        test = f'cl_next_local({before})=={at<<32|after}'
    else:
        raise ValueError(row)
    cases[tag].append('  if not ('+test+'): return false\n')
def replay(tags):
    body = ''
    for tag in tags:
        for i in range(0,len(cases[tag]),12):
            body += f'\npub fn test_cl_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            if tag == 'operand':
                body += '  var buf: FixedArray[u64,1]=fixed_new()\n'
            body += ''.join(cases[tag][i:i+12])+'  return true\n'
    return body
def parity(code, name, success=True):
    (work/(name+'.lsrk')).write_text(code)
    return run(laser,'test',name+'.lsrk',log=name,success=success)
parity_log = parity(source+replay(cases),'parity').stdout
print(parity_log, flush=True)
passed, total = map(int,re.search(r'(\d+)/(\d+) passed',parity_log).groups())
assert passed==total and total>0
mutations = [
    ('identity','0x100000001b3','0x100000001b5'),
    ('operand','n>maximum','n>=maximum'),
    ('operand','maximum=255','maximum=254'),
    ('operand','maximum=4294967295','maximum=4294967294'),
    ('operand','maximum=18446744073709551615','maximum=18446744073709551614'),
    ('local','as_u64(count)+1','as_u64(count)+2'),
    ('local','0xffffffff00000000|as_u64(count)','0xffffffff00000000|0'),
]
for i,(tag,old,new) in enumerate(mutations):
    assert source.count(old)==1,old
    p = parity(source.replace(old,new)+replay([tag]),'mut'+str(i),False)
    if not p.returncode or 'test_cl_' not in p.stdout:
        sys.exit(f'mutation {old} not refused by replay: {p.stdout[:700]}')
print(len(mutations),'mutations refused')
run(laser,'build','lower.lsrk','--release','--lean','--target=wasm32',
    '--wasm-export','laser_cl_compiler_identity','--wasm-export','laser_cl_next_local',log='wasm')
run('node',oracle/'wasm.js',log='wasm_run')
vectors = oracle/'vectors.tsv'
if vectors.exists() and vectors.read_text()!=raw:
    sys.exit('oracle drift, inspect scratch vectors.log')
vectors.write_text(raw)
ev = dict(pins=pins, host=platform.platform(), rust=run('rustc','--version',cwd=tree).stdout.strip(),
          source_sha256=hashlib.sha256(source.encode()).hexdigest(),
          vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),
          rung1=dict(commands=['laser verify lower.lsrk --lean',
                     'laser build lower.lsrk --release --lean --static-lib liblower.a --emit-abi abi',
                     'laser build operand.lsrk --release --lean --static-lib liboperand.a',
                     'laser build lower.lsrk --release --lean --target=wasm32 --wasm-export laser_cl_compiler_identity --wasm-export laser_cl_next_local',
                     'node oracle/wasm.js'], approved=approved, residual=sites-approved, wasm_calls=3),
          rung2=dict(commands=[' '.join(cargo),'rustc -O vectors.rs (see oracle/check.py)',
                               './vectors','laser test parity.lsrk','laser test mutN.lsrk'],
                     tests=passed, vectors={t:len(v) for t,v in cases.items()},
                     mutations_refused=len(mutations)),
          rung3=None)
(src/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
