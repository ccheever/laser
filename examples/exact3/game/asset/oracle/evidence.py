import json,os,platform,re,hashlib
from pathlib import Path
d=Path(os.environ['S'])
load=lambda n:json.loads((d/(n+'.json')).read_text())

report=dict(load('revisions'),rustc=(d/'rustc-version').read_text().strip(),host=platform.platform(),
    source_sha256=hashlib.sha256((d/'asset.lsrk').read_bytes()).hexdigest())
report['1']={'commands':['laser build --release --lean --target=native64 --emit-abi','laser verify --lean --target={native64,wasm32} --json','laser build --release --lean --target=wasm32']}
for target in ['native64','wasm32']:
    v=load(target)
    assert v['ok'] and v['lean_certify_ok']
    good=v['lean_approved_sites']
    report['1'][target]=dict(approved=good,residual=v['lean_total_sites']-good,functions=v['total_fns'])
t=(d/'test.log').read_text()
n,total=map(int,re.search(r'(\d+)/(\d+) passed',t).groups())
assert n==total and n>0
report['2']=dict(commands=['cargo build --offline --locked -p exact-game-asset -p exact-game-core','python3 oracle/harvest.py','rustc oracle/vectors.rs + run','python3 oracle/replay.py','laser test suite.lsrk --target=native64','cargo build --target wasm32-unknown-unknown --offline --locked -p exact-game-asset --example asset_refusals_wasm --release','node oracle/wasm.mjs','python3 oracle/mutate.py'],vectors=load('counts'),parity_tests=n,wasm=(d/'wasm.log').read_text().strip(),mutations=(d/'mutations.log').read_text().splitlines())
assert f'wasm32 {n} passed' in report['2']['wasm']
assert report['2']['wasm'].count('matches Rust')==3
report['2']['commands'].append('bash oracle/campaign.sh (kmutate --seed 1 --max 40 per K file)')
report['2']['campaign']=load('campaign')
assert report['2']['campaign']['files']==len(list(Path('.').glob('*.lsrk')))
assert report['2']['campaign']['table_sha256']==hashlib.sha256((d/'mutation-results.tsv').read_bytes()).hexdigest()
report['2']['vector_count']=sum(load('counts').values())
report['2']['vectors_sha256']=hashlib.sha256((d/'vectors').read_bytes()).hexdigest()
report['2']['mutation_count']=len(report['2']['mutations'])
report['3']=dict(commands=['cargo test --locked --offline -p {exact-game-asset,exact-game-clips} (stock)','bash oracle/adapter/run.sh (same Cargo tests in source overlay)','python3 oracle/integrated.py'],packages=load('integration'))
report["3"]["example_exports"]=len((d/"example.log").read_text().split())
report['3']['probe_lines']=len((d/'probe.log').read_text().splitlines())
report['3']['probe_sha256']=hashlib.sha256((d/'probe.log').read_bytes()).hexdigest()
report['3']['const_adapter']='RUSTC_BOOTSTRAP=exact_game_asset for const_eval_select in scratch only'
report['3']['functions_entered']=len((d/'integrated-functions.txt').read_text().splitlines())
# R9: every public method enters its own K symbol, and each seeded skip fails.
report['3']['dispatch']=load('dispatch')
assert report['3']['dispatch']['skip_refused']==report['3']['dispatch']['skip_total']>0
# R9 per entry: each dispatch call with its K answer changed must change,
# but for entries recorded with the reason no caller can observe it.
report['3']['poison']=load('poison')
p=report['3']['poison']
assert p['entries']==report['3']['dispatch']['methods_checked'] and all(e['reason'] for e in p['accepted'])
assert p['refused']+len(p['accepted'])==p['entries']
# R11: generated inputs through the stock and the K-backed crate in one process.
fuzz=(d/'fuzz.log').read_text().splitlines()
entries={}
for line in fuzz:
    if line.startswith('total '):
        continue
    name,count,*classes=line.split('\t')
    entries[name]=dict(cases=int(count),outcomes=dict(c.rsplit('=',1) for c in classes))
total=int(fuzz[-1].split()[1])
assert fuzz[-1].startswith('total ') and total==sum(e['cases'] for e in entries.values())
assert all(e['cases']>=int(os.environ.get('FUZZ_CASES','1000000'))//10 for e in entries.values())
# An entry whose every case panics exercised nothing past the panic.
idle=[n for n,e in entries.items() if all(k.startswith('panic:') for k in e['outcomes'])]
assert not idle,f'fuzz entries that only panic: {idle}'
report['3']['fuzz']=dict(command='oracle/fuzz.rs VECTORS CASES SEED (stock and overlay crates linked together)',
    cases_per_entry=int(os.environ.get('FUZZ_CASES','1000000')),seed=int(os.environ.get('FUZZ_SEED','1')),
    total=total,differences=0,entries=entries)
report['vendor']=(d/'base.log').read_text().splitlines()
# The tree this evidence describes: every tracked file of the crate but this one.
import subprocess
listed=subprocess.run(['git','ls-files','.'],capture_output=True,text=True)
if listed.returncode==0:
    files=sorted(listed.stdout.split())
    commit=subprocess.run(['git','rev-parse','HEAD'],capture_output=True,text=True).stdout.strip()
    dirty=[l for l in subprocess.run(['git','status','--porcelain','.'],capture_output=True,text=True).stdout.splitlines()
           if l.strip() and not l.endswith('evidence.json')]
else:
    files=sorted(str(f) for f in Path('.').rglob('*') if f.is_file() and '__pycache__' not in f.parts)
    commit,dirty=None,['not a git checkout']
files=[f for f in files if f!='evidence.json']
h=hashlib.sha256()
for f in files:
    h.update(f.encode()+b'\0'+hashlib.sha256(Path(f).read_bytes()).digest())
report['tree']=dict(commit=commit,files=len(files),files_sha256=h.hexdigest(),uncommitted=dirty)
(d/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
