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
for trial in mutations:
    trial.pop('seconds')  # Timing belongs in the scratch logs.
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
report=dict(compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],host=platform.platform(),rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    sources={name:sha(root/name) for name in (root/'sources.txt').read_text().split()},
    rung1=dict(commands=['laser verify joined.lsrk --lean --target=native64','laser build {joined,graph}.lsrk --release --lean --target={native64,wasm32}'],approved=approved,residual=residual,modules=json.loads(read('joined.json'))),
    rung2=dict(commands=['cargo test --offline --locked -p contract-syntax (capture)','./vectors','./compare cases.bin','./compare inputs.bin','./probe','laser test tests.lsrk','laser test checkframes.lsrk --pilot-fuel 200000000','node oracle/wasm.js {joined,graph}.wasm','./generate 1000000','laser test mutant.lsrk','laser test seedtests.lsrk --pilot-fuel 200000000','kmutate FILE --root . --run "python3 -B oracle/trial.py" --seed 1017 --max 1 (2 for gestures)'],
        launch=passed('parity.log'),frames_and_retry=passed('frames.log'),harvest=read('harvest.txt').strip(),cases=sum(1 for _ in open('expected.out','rb')),inputs=sum(1 for _ in open('stock.out','rb')),probes=sum(1 for _ in open('probes.out','rb')),
        wasm={p:read(p).splitlines() for p in ('wasm-test.log','graph-test.log')},generated=read('generate.log').splitlines(),vectors=read(root/'oracle/answers.sha256').splitlines(),
        launch_fault=int('FAIL test_cs_launch' in read('mutant.log')),tag_and_error_faults=read('seed.log').count('FAIL test_cs_steps_seed_'),kmutate_refused=sum(t['result']=='refused' for t in mutations),kmutate=mutations),
    rung3=dict(command='cargo test --offline --locked -p contract-syntax -p contract-validate',passed=integrated))
data=json.dumps(report,indent=2)+'\n'
Path('evidence.json').write_text(data)
# The lead runs in a fresh copy and reads the group-local file.
(root/'evidence.json').write_text(data)
print('rung 3',integrated,'evidence',Path('evidence.json').resolve())
