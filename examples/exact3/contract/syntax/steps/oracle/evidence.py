"""Counts below come from completed subprocess logs in this fresh run."""
from pathlib import Path
import hashlib,json,os,platform,re,subprocess
root=Path(__file__).resolve().parents[1]
def read(p):return Path(p).read_text()
def passed(p):
    a,b=map(int,re.search(r'(\d+)/(\d+) passed',read(p)).groups())
    assert a==b and a
    return a
def sites(path, pattern):
    match = re.search(pattern, read(path))
    assert match, path
    approved, total = map(int, match.groups())
    assert 0 <= approved <= total
    return dict(approved=approved, total=total, residual=total-approved)

def module(path):
    header = read(path).splitlines()[:2]
    commit = re.search(r'git ([0-9a-f]{12,40})',header[0])[1]
    assert os.environ["K_PIN"].startswith(commit), (path, commit)
    return sites(path, r'provenance: (\d+)/(\d+) ')

# Verification covers one module. A graph build reports all modules.
verified = r'(\d+)/(\d+) sites Lean-certified'
built = r'LEAN (\d+)/(\d+)'
joined = sites('verify.log', verified)
assert module('abi/joined.rs') == joined
assert sites('native.log', r'(\d+)/(\d+) CheckIr sites approved by Lean') == joined
assert sites('wasm.log', built) == joined
modules = {p.stem:module(p) for p in sorted(Path('graph-abi').glob('*.rs'))}
assert sites('graph-verify.log', verified) == modules['graph']
graph = {key:sum(m[key] for m in modules.values()) for key in joined}
assert sites('graph-native.log', built) == graph
assert sites('graph-wasm.log', built) == graph
print('Lean joined', joined, 'graph', graph)
def tests(path):
    counts={'contract-syntax':0,'contract-validate':0}
    suite=None
    for line in read(path).splitlines():
        if 'Running ' in line:
            suite='contract-validate' if 'contract-validate/' in line or 'allowlist_regressions.rs' in line else 'contract-syntax'
        if line.startswith('test result:'):
            assert 'ok.' in line and ' 0 failed' in line
            counts[suite]+=int(re.search(r'(\d+) passed',line)[1])
    return counts
integrated=tests('integrated.log')
stock=tests('harvest.log')
assert all(integrated.values()) and stock['contract-syntax']==integrated['contract-syntax']
mutations=json.loads(read('mutants.json'))
sweep=json.loads(read('sweep.json'))
mode=os.environ['STEPS_MUTATION_RUN']
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
for binary in ['joined.wasm','graph.wasm']:
    assert 'checks passed' in read(binary+'.limits.log')
    assert 'wasm calls passed' in read(binary+'.extra.log')
import csv
with (root/'coverage.csv').open() as stream:
    rows=list(csv.DictReader(stream))
assert len(rows)==len(set(r['rust_path'] for r in rows))==6
for row in rows:
    file=Path(os.environ['RUST_TREE'])/row['rust_path']
    assert int(row['rust_lines'])==file.read_bytes().count(b'\n'),file
    assert row['kind']=='src' and row['rung']=='3' and row['status']=='complete'
    for name in row['k_paths'].split():
        assert (root.parent/name).is_file()
skips = read('bypass.log').splitlines()
refused = [line.split()[-1] for line in skips if line.startswith('Rust-answer bypass refused ')]
assert len(set(refused)) == len(refused) == 9
generated = read('generate.log').splitlines()
assert f"{len(refused)} adapter skips rejected" in generated
assert f"{len(refused)} altered K replies detected" in generated
ids = [int(n) for n in re.findall(r'FAIL test_cs_steps_seed_(\d+):',read('seed.log'))]
wasm = {p:read(p).splitlines() for p in ('wasm-test.log','graph-test.log',
                                        'joined.wasm.extra.log','graph.wasm.extra.log')}
assert wasm['joined.wasm.extra.log'] == wasm['graph.wasm.extra.log']
report = dict(
    compiler=os.environ['K_PIN'], exact3=os.environ['EXACT3_PIN'], host=platform.platform(),
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    sources={name:sha(root/name) for name in (root/'sources.txt').read_text().split()},
    rung1=dict(
        commands=['laser verify {joined,graph}.lsrk --lean --target=native64',
                  'laser build {joined,graph}.lsrk --release --lean --target={native64,wasm32}'],
        joined=joined,graph=graph,graph_modules=modules,
        imports=[l for l in read('graph.lsrk').splitlines() if l.startswith('from "')],
        joined_sha256=sha('joined.lsrk'),
        graph_sources={m:sha(m+'.lsrk') for m in modules},
        modules=json.loads(read('joined.json'))),
    rung2=dict(
        commands=['cargo test --offline --locked -p contract-syntax (capture)',
                  './vectors','./compare cases.bin','./compare inputs.bin',
                  'cd extra && ../compare cases.bin','./probe',
                  'laser test tests.lsrk --json',
                  'laser test checkframes.lsrk --json --pilot-fuel 200000000',
                  'node oracle/wasm.js {joined,graph}.wasm (main and extra)',
                  './generate 1000000','laser test mutant.lsrk --json',
                  'laser test seedtests.lsrk --json --pilot-fuel 200000000',
                  'node oracle/limits.js {joined,graph}.wasm','python3 oracle/adapter/bypass.py',
                  'python3 oracle/audit.py' if mode=='recorded' else 'bash oracle/mutate.sh'],
        launch=passed('parity.log'),frames_and_retry=passed('frames.log'),
        harvest=read('harvest.txt').strip(), cases=sum(1 for _ in open('expected.out','rb')),
        inputs=sum(1 for _ in open('stock.out','rb')),probes=sum(1 for _ in open('probes.out','rb')),
        supplemental=sum(1 for _ in open('extra/expected.out','rb')),
        extra_vectors={p:sha('extra/'+p) for p in ('cases.bin','expected.out','calls.bin')},
        wasm=wasm,generated=generated,vectors=read('answers.sha256').splitlines(),
        launch_fault=int('FAIL test_cs_launch' in read('mutant.log')),
        tag_and_error_faults=sum(i<61 or i>=501 for i in ids),
        boundary_faults=sum(61<=i<=64 for i in ids),
        kmutate_mode=mode,kmutate_compiler=sweep["compiler"],
        sweep_sha256=sha('sweep.json'),
        kmutate_refused=sum(t['result']=='refused' for t in mutations),kmutate=mutations),
    rung3=dict(command='cargo test --offline --locked -p contract-syntax -p contract-validate',
               passed=integrated,adapter_entries=len(refused),rust_answer_bypasses_rejected=refused))
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print('rung 3',integrated,'evidence',Path('evidence.json').resolve())
