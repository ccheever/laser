"""Counts below come from completed subprocess logs in this fresh run."""
from pathlib import Path
import hashlib,json,os,platform,re,subprocess
root=Path(__file__).resolve().parents[1]
def read(p):return Path(p).read_text()
def passed(p):
    a,b=map(int,re.search(r'(\d+)/(\d+) passed',read(p)).groups())
    assert a==b and a
    return a
approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',read('verify.log')).groups())
residual=total-approved
for p in ['native.log','graph-native.log','wasm.log','graph-wasm.log']:
    assert f'{approved}/{total}' in read(p),p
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
sweep=json.loads((root/'oracle/sweep.json').read_text())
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
report=dict(compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],host=platform.platform(),rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    sources={name:sha(root/name) for name in (root/'sources.txt').read_text().split()},
    rung1=dict(commands=['laser verify joined.lsrk --lean --target=native64','laser build {joined,graph}.lsrk --release --lean --target={native64,wasm32}'],approved=approved,residual=residual,imports=read('graph.lsrk').splitlines()[0],joined_sha256=sha('joined.lsrk'),graph_sha256=sha('graph.lsrk'),fields_sha256=sha('syntax_fields.lsrk'),modules=json.loads(read('joined.json'))),
    rung2=dict(commands=['cargo test --offline --locked -p contract-syntax (capture)','./vectors','./compare cases.bin','./compare inputs.bin','cd extra && ../compare cases.bin','./probe','laser test tests.lsrk','laser test checkframes.lsrk --pilot-fuel 200000000','node oracle/wasm.js {joined,graph}.wasm','./generate 1000000','laser test mutant.lsrk','laser test seedtests.lsrk --pilot-fuel 200000000','node oracle/limits.js {joined,graph}.wasm','python3 oracle/audit.py' if mode=='recorded' else 'bash oracle/mutate.sh' ],
        launch=passed('parity.log'),frames_and_retry=passed('frames.log'),harvest=read('harvest.txt').strip(),cases=sum(1 for _ in open('expected.out','rb')),inputs=sum(1 for _ in open('stock.out','rb')),probes=sum(1 for _ in open('probes.out','rb')),
        supplemental=sum(1 for _ in open('extra/expected.out','rb')),extra_vectors={p:sha('extra/'+p) for p in ('cases.bin','expected.out','calls.bin')},
        wasm={p:read(p).splitlines() for p in ('wasm-test.log','graph-test.log','joined.wasm.extra.log','graph.wasm.extra.log')},generated=read('generate.log').splitlines(),vectors=read(root/'oracle/answers.sha256').splitlines(),
        launch_fault=int('FAIL test_cs_launch' in read('mutant.log')),tag_and_error_faults=read('seed.log').count('FAIL test_cs_steps_seed_'),kmutate_mode=mode,kmutate_compiler=sweep["compiler"] if mode=='recorded' else os.environ["K_PIN"],sweep_sha256=sha(root/'oracle/sweep.json'),kmutate_refused=sum(t['result']=='refused' for t in mutations),kmutate=mutations),
    rung3=dict(command='cargo test --offline --locked -p contract-syntax -p contract-validate',passed=integrated))
data=json.dumps(report,indent=2)+'\n'
Path('evidence.json').write_text(data)
# Only the lead's disposable copy omits the committed evidence.
if not (root/'evidence.json').exists():
    (root/'evidence.json').write_text(data)
print('rung 3',integrated,'evidence',Path('evidence.json').resolve())
