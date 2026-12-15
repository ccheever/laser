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
(d/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
