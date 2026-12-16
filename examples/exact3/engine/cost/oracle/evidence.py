"""Assemble evidence only after running both bindings and the dependent."""
from collections import Counter
from compare import compare
from parity import parity
from hashlib import sha256
from pathlib import Path
import json, os, platform, re, subprocess

s = Path(os.environ['EC_DIR'])
root = Path(os.environ['RUST_TREE'])
def read(name):
    return (s/name).read_text()

def digest(path):
    return sha256(path.read_bytes()).hexdigest()

def sites(filename, pattern):
    approved, total = map(int, re.search(pattern, read(filename)).groups())
    return dict(approved=approved, total=total, residual=total-approved)

def suite(name):
    log = read(name+'.log')
    counts = Counter()
    for record in re.finditer(r'test result: .*?(\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out', log):
        counts.update(dict(zip(('passed','failed','ignored','measured','filtered_out'), map(int,record.groups()))))
    failures = re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
    output = []
    for panic in re.findall(r"^thread '.*?panicked at .*(?:\n[^\n]+){1,3}",log,re.M):
        output.append(re.sub(r" \(\d+\) panicked", " panicked", panic))
    if not counts:
        output.append(log[-1500:].replace(str(root), '$RUST_TREE').replace(str(s),'$EC_DIR'))
    return dict(command=read(name+'.command').strip(), exit=int(read(name+'.exit')),
                counts=counts, failures=failures, output=output)

build = sites('build.log',r'(\d+)/(\d+) CheckIr sites approved')
assert 'PROVED' in read('verify.log') and 'LEAN CHECKED' in read('verify.log')
wasm = sites('wasm.log',r'LEAN (\d+)/(\d+)')
tests=json.loads(read('test.json'))['passed']
assert tests==int(re.search(r'(\d+) wasm replays',read('wasm-test.log'))[1])
automatic=json.loads((Path(os.environ['CARGO_TARGET_DIR'])/'ec-faults/results.json').read_text())
mutations = read('mutations.log').splitlines()
targeted=json.loads(read('targeted.json'))
cached=Path('oracle/targeted.json')
prior=json.loads(cached.read_text()) if cached.exists() else {}
reused=sum(prior['results'].get(k)==v for k,v in targeted['results'].items()) if prior.get('inputs')==targeted['inputs'] else 0
assert mutations and all(m.startswith('refused ') for m in mutations)
vectors = Counter()
for f in ['vectors','host']:
    entries = Path('oracle',f+'.jsonl').read_text().splitlines()
    vectors.update(json.loads(line)[0] for line in entries)
    for name in (['reference','adapter'] if f=='vectors' else ['host']):
        if f=='vectors':
            compare(s/(name+'.jsonl'))
        else:
            assert entries==read(name+'.jsonl').splitlines()
runs = {k:suite(k) for k in ['reference','adapter','reference-ignored','adapter-ignored','dependent']}
outcome=parity(runs,read)
sources = {str(p.relative_to(root)):digest(p) for p in sorted((root/'engine/cost').rglob('*')) if p.is_file()}
challenge=json.loads(read('challenge.json'))
challenge['matched_panics']=[l for l in read('challenge.log').splitlines() if l.startswith('panic ')]
base=Path('vendor/base')
evidence = dict(
    base_snapshot=(base/'SNAPSHOT').read_text().strip(),
    base_sha256={p.name:digest(p) for p in sorted(base.glob('*.lsrk'))},
    rust_pin=os.environ['EXACT3_PIN'],
    compiler_pin=os.environ['EC_COMPILER_PIN'],
    compiler_binary_sha256=digest(Path(os.environ['LASER'])),
    lean_checker_sha256=digest(Path(os.environ['LASER_LEAN_CHECK'])),
    source_audit=read('audit.log').strip(), host=platform.platform(), rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    rust_sources_sha256=sources, joined_k_sha256=digest(s/'cost.lsrk'),
    rungs={
        1:dict(commands=['python3 ../../base/refresh.py vendor/base','laser build cost.lsrk --lean --release --emit-abi abi',
                         'laser verify cost.lsrk --lean',
                         'laser build cost.lsrk --target=wasm32 --lean --release -o cost.wasm'],
               native=build,wasm=wasm,wasm_bytes=(s/'cost.wasm').stat().st_size),
        2:dict(commands=['python3 oracle/host.py', 'python3 oracle/replay.py',
                         'laser build replay.lsrk --target=wasm32 --release --lean -o test.wasm',
                         'node oracle/wasm.js test.wasm', 'laser test replay.lsrk --json','python3 oracle/validate.py','python3 oracle/profiles.py',
                         'python3 oracle/mutate.py', './oracle/km.sh *.lsrk', 'python3 oracle/workspace.py',
                         runs['reference']['command'], 'python3 oracle/observe.py reference',
                         'source oracle/adapter/stage.sh',runs['adapter']['command'],
                         'python3 oracle/observe.py adapter','python3 oracle/compare.py reference',
                         'python3 oracle/compare.py adapter','cmp oracle/host.jsonl host.jsonl',
                         'python3 oracle/challenge.py','python3 oracle/cache_test.py','python3 oracle/parity_test.py'],
               adapter_challenge=challenge, counter_profiles=json.loads(read('profiles.json')),
               zero_sign_pairs=read('zeros.log').splitlines(),
               targeted_reused=reused,
               targeted_sha256=digest(s/'targeted.json'),
               sweep_cache_sha256=digest(Path('oracle/sweeps.json')),
               sweeps_reused=re.findall(r'^retained (\S+)',read('automatic.log'),re.M),
               vector_sha256={key:digest(Path('oracle',key+'.jsonl')) for key in ('vectors','host')},
               vectors=vectors,
               not_run=[] if platform.system()=='Darwin' else ['native measured drives require macOS process counters'],
               native_reference_records=len(read('reference.jsonl').splitlines()),
               native_adapter_records=len(read('adapter.jsonl').splitlines()),
               deterministic_host_records=len(read('host.jsonl').splitlines()),
               replay_scope='K request and result fields, private state and refusals. Full engine traces compared via native ABI only.',
               native_O3=tests,ASan_UBSan=tests,Pilot=tests,wasm=tests,
               mutants_refused=len(mutations),witnesses=mutations,
               kmutate=automatic, survivor_ledger_sha256=digest(Path('mutation-survivors.tsv'))),
        3:dict(parity=outcome,passed=all(runs[k]['exit']==0 for k in ['reference','adapter','dependent']),
               ordinary_failed_cases_equal=runs['reference']['failures']==runs['adapter']['failures'],
               runs=runs)})
Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')

print('Stock-relative gate',outcome,'rung 3',evidence['rungs'][3]['passed'])
if not all(outcome.values()):
    raise SystemExit('Cargo results diverged or a suite did not complete')
