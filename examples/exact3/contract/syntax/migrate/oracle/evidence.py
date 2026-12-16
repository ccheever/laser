"""Publish only complete checks, with the inputs and tool identities of this run."""
import csv
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
from pathlib import Path

d = Path(sys.argv[1])
def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()

def read(p):
    return Path(p).read_text()

def measure(p):
    return int(read(p).strip())

def lean(path):
    approved, total = map(int, re.search(r'(\d+)/(\d+) (?:CheckIr sites approved by Lean|sites Lean-certified)', read(path)).groups())
    return dict(approved=approved, residual=total-approved, total=total)

def suites():
    # Cargo may give several different test binaries the same stem.
    counts={'contract-syntax':0,'contract-lower':0}
    current=None
    for line in read("integrated.log").splitlines():
        if "Running " in line:
            if "/contract-syntax/" in line or "contract/syntax/" in line:
                current="contract-syntax"
            elif "/contract-lower/" in line or "contract/lower/" in line:
                current="contract-lower"
            else:
                raise ValueError(line)
        if "Doc-tests" in line:
            current=line.split()[-1].replace('_','-')
        if line.startswith("test result:"):
            passed,failed=map(int,re.search(r'ok\. (\d+) passed; (\d+) failed',line).groups())
            assert not failed
            counts[current]+=passed
    assert all(counts.values())
    return counts

sources=(d/'sources.txt').read_text().splitlines()
with (d/'coverage.csv').open() as f:
    coverage=list(csv.DictReader(f))
assert len(coverage)==3
for row in coverage:
    path=Path(os.environ["RUST_TREE"])/row['rust_path']
    assert int(row["rust_lines"])==path.read_bytes().count(b'\n')
    if row["kind"]=="test":
        assert path.read_bytes()==(Path("work")/row['rust_path']).read_bytes()

passed=json.loads(read('test.json'))
assert passed['ok'] and passed['failed']==0 and passed['passed']>0
assert passed['arms']==['native-o3','native-asan-ubsan','pilot']
assert len(passed['entries'])==1 and passed['entries'][0]['status']=='complete'
assert passed['entries'][0]['path']=='replay.lsrk'
assert all(t['status']=='passed' for t in passed['entries'][0]['tests'])
calls=read('calls').splitlines()
cases=set(row.split('\t')[0] for row in calls)
assert len(calls)==measure('compared')
assert len(cases)==read('work/contract/syntax/tests/it/migrate.rs').count('#[test]')
assert all('test migrate::'+case+' ... ok' in read('integrated.log') for case in cases)
assert measure('generated')>=1000000
assert measure('wasm.count')==len(read('observed.txt').splitlines())+len(read('ids').splitlines())
assert measure('wasm.count')==measure('graph.count')
sites=lean('verify.log')
assert sites==lean('native.log')
assert f"{sites['approved']}/{sites['total']}" in read('wasm.log')
assert os.environ['K_PIN'][:12] in read('abi/migration.rs').splitlines()[0]
assert read('migration.lsrk')==read('replay.lsrk')[:len(read('migration.lsrk'))]
mutants=[]
for name in sources:
    with Path('mutation',name+'.tsv').open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==2 and all(row['file']==name and row['result']=='refused' for row in rows),rows
    for r in rows:
        assert (d/name).read_text().splitlines()[int(r['line'])-1].strip()==r['source']
        del r['seconds']
    mutants.extend(rows)
bypasses=read('skipped').splitlines()
assert len(set(bypasses))==6
report=dict(
    exact3=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],host=platform.platform(),
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    sources={name:sha(d/name) for name in sources},
    rung1=dict(commands=['python3 ../oracle/join.py . lex tree members cursor migrate',
                         'python3 oracle/focus.py joined.lsrk --abi >migration.lsrk',
                         'laser verify migration.lsrk --lean --target=native64',
                         'laser build migration.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libmigration.a',
                         'laser build migration.lsrk --lean --release --target=wasm32',
                         'laser build graph.lsrk --lean --release --target=wasm32'],
               **sites,wasm_bytes=Path('migration.wasm').stat().st_size,
               focused_sha256=sha('migration.lsrk'),graph_sha256=sha('graph.lsrk'),
               modules=json.loads(read('joined.json'))),
    rung2=dict(commands=['cargo build --offline --locked --release -p contract-syntax',
                         './capture','./inputs','./compare verify','./compare generate',
                         'python3 oracle/skip.py test','laser test replay.lsrk --json --pilot-fuel 200000000',
                         'node oracle/wasm.js migration.wasm','node oracle/wasm.js graph.wasm',
                         'kmutate FILE --root . --run "python3 -B oracle/mutant.py" --max 2 --seed 1741'],
               harvested=len(calls),cases=len(cases),calls_sha256=sha('calls'),
               observed_sha256=sha('observed.txt'),replay_sha256=sha('replay.lsrk'),
               compared=measure('compared'),generated_per_public_entry=measure('generated'),
               arms=passed['arms'],passed=passed['passed'],wasm=measure('wasm.count'),
               graph_wasm=measure('graph.count'),bypasses_refused=bypasses,
               mutations_refused=len(mutants),mutations=mutants),
    rung3=dict(commands=['cargo test --offline --locked -p contract-syntax -p contract-lower'],
               tests=suites(),migration_cases=len(cases),adapter={p.name:sha(p) for p in (d/'oracle/adapter').glob('*.rs')})
)
for target in (Path('.'),d):
    (target/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print('Lean',sites,'three arms',passed['passed'],'wasm',measure('wasm.count'),'mutations',len(mutants),'integration',report['rung3'])
