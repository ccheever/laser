"""Called only after every required subprocess in check.sh succeeded."""
import hashlib, json, os, platform, re, subprocess, sys
from pathlib import Path

id, directory = sys.argv[1:3]
d = Path(directory)
wasm = sys.argv[-1]=='yes'
def read(suffix):
    return Path(id+'-'+suffix).read_text()
def count(suffix):
    data = read(suffix).split()
    return dict(commands=int(data[1]), output_bytes=int(data[3]))

lean = {}
for target in ('native64', 'wasm32'):
    j = json.loads(read(target+'.json'))
    assert j['ok'] and j['lean_certify_ok'] and j['verification_mode']=='lean4'
    n, total = j['lean_approved_sites'],j['lean_total_sites']
    lean[target] = dict(approved=n,residual=total-n,total=total)
tests=json.loads(read('tests.json'))
assert tests['ok'] and len(tests['arms'])==3
seeds=json.loads(read('mutations.json'))
mutations=seeds['refused']
assert len(mutations)==len((d/'oracle/mutations.tsv').read_text().splitlines())
results=[]
for line in read('integration.log').splitlines():
    if 'Running ' in line:
        suite=line.split('Running ',1)[1].split(' (')[0]
    if line.startswith('test result:'):
        passed,failed,ignored,_,filtered=map(int,re.findall(r'(\d+) (?:passed|failed|ignored|measured|filtered out)',line))
        assert failed==0
        results.append(dict(suite=suite,passed=passed,ignored=ignored,filtered=filtered))
assert sum(r['passed'] for r in results)>{'gdur':8,'sm':3,'sapi':3,'sfl':1}[id]
diff=dict(commands=[
    'bash -eu -o pipefail store/api/oracle/setup.sh',
    'rustc --cfg harvest -O (see store/api/oracle/run.sh) and compare to oracle/vectors.{in,out}.gz',
    f'laser test {id}_tests.lsrk --target=native64 --json',
    f'python3 store/api/oracle/mutate.py {id} $dir',
    f'./{id}-debug and ./{id}-release, each followed by node store/api/oracle/wasm.js {id}'],
    arms=tests['arms'],tests=tests['passed'],rust_vectors=count('count'),
    native={arm:count(arm+'.count') for arm in ('debug','release')},
    wasm32={arm:count(arm+'.wasm-count') for arm in ('debug','release')} if wasm else 'skipped (no wasm-ld)',
    refused=len(mutations), mutations=mutations, mutation_inputs=seeds['inputs'])
if id in ('sfl','sapi'):
    script='store/files/oracle/shared.py' if id=='sfl' else 'store/api/oracle/refusal.py'
    diff['commands'].append('python3 ' + script + ' ' + sys.argv[-1])
    diff['shared']=json.loads(read('shared.json'))
if id=='gdur':
    diff['commands'].append('bash -eu -o pipefail game/durable/oracle/names.sh')
    archive=json.loads(read('archives.json'))
    diff['archive_session']=archive['passed'] if archive else 'skipped (game/core absent)'
    diff['extra_name_pairs']=int(re.search(r'(\d+) name comparisons', read('names.log'))[1])
report=dict(crate='/'.join(d.parts[-2:]),rust_pin=os.environ['EXACT3_PIN'],
    compiler_pin=os.environ['K_PIN'],
    rustc_version=subprocess.check_output(['rustc','--version'],text=True).strip(),
    host=platform.system()+' '+platform.release()+' '+platform.machine(),
    joined_sha256=hashlib.sha256(Path(id+'.lsrk').read_bytes()).hexdigest(),
    command='./check.sh',rung=3,rungs={
        '1':dict(commands=[f'laser verify {id}.lsrk --target=$target --lean --json',
            f'laser build {id}.lsrk --target=$target --release --lean (see store/api/oracle/run.sh)'],targets=lean),
        '2':diff,
        '3':dict(adapter=json.loads(read('calls.json')),commands=[line for line in (d/'oracle/adapter/run.sh').read_text().splitlines() if line.startswith(('cargo ', 'python3 "$common/adapter/audit.py"'))],
                 passed=sum(r['passed'] for r in results),ignored=sum(r['ignored'] for r in results),suites=results)})
if id!='sfl':
    owner = d.parents[1]/'store/api/native/backing.lsrk'
    report['rungs']['1']['commands'].append('laser build store/api/native/backing.lsrk --release --lean --owner SapiBacking --emit-abi backing')
    report['owner_sha256']=hashlib.sha256(owner.read_bytes()).hexdigest()
if wasm: assert diff['native']==diff['wasm32']
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print(report['crate'],'rung 3',tests['passed'],'K tests',len(mutations),'refused',report['rungs']['3']['passed'],'integrated')

# Write the new report even on drift so the maintainer can inspect it.
# Host/version strings and optional suites can legitimately vary by checkout.
saved=json.loads((d/'evidence.json').read_text())
changes=[]
def compare(key, current, previous):
    if current != previous:
        changes.append(key)

for key in ('compiler_pin','rust_pin','joined_sha256','owner_sha256'):
    compare(key, report.get(key), saved.get(key))
for stage, keys in [('1',['targets']), ('2',['tests','arms','mutations','mutation_inputs','native','rust_vectors']),
                    ('3',['adapter','passed','ignored'])]:
    for key in keys:
        compare(stage+'.'+key, report['rungs'][stage][key], saved['rungs'][stage].get(key))
if id in ('sfl','sapi'):
    compare('shared.sha256', diff['shared']['sha256'], saved['rungs']['2'].get('shared',{}).get('sha256'))
if changes:
    sys.exit(f"Stale {d.name}/evidence.json ({', '.join(changes)}). Review {Path('evidence.json').resolve()}")
