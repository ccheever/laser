import hashlib,json,platform,re,sys
from pathlib import Path
src=Path(sys.argv[1])
def read(name):
    return Path(name).read_text()
def counts(name):
    return list(map(int,re.findall(r'test result: ok\. (\d+) passed',read(name))))
r={}
for t in ['native64','wasm32']:
    ok,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',read(t+'.verify')).groups())
    r[t]={'approved':ok,'residual':total-ok}
tests=json.loads(read('replay.log'))
assert tests['ok'] and tests['passed']==int(read('wasm.log').split()[0])
mutations=read('mutations.log').count('rejected ')
assert mutations>0
result=dict(rust='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',laser='af0e038d40604495d1dd9d5f1d0fccee0baa4487',
    host=platform.platform(),rungs={
    '1':dict(commands=['laser verify --lean --target={native64,wasm32}','laser build --release --lean --target=native64'],production=r),
    '2':dict(commands=['bash oracle/workspace.sh '+src.name,'cargo run --release --offline --locked --bin record','laser test replay.lsrk --target=native64 --json','laser build replay.lsrk --release --lean --target=wasm32','node oracle/wasm.cjs replay.wasm','cargo rustc --release --offline --locked + native differential','python3 oracle/mutate.py'],
             rust_tests=sum(counts('reference.log')),tests=tests['passed'],arms=tests['arms'],wasm=tests['passed'],vectors=read('counts.txt').strip(),sha256=hashlib.sha256(Path('vectors.bin').read_bytes()).hexdigest(),mutations=mutations,differential=read('diff.log').splitlines()),
    '3':dict(commands=['bash oracle/integrate.sh',*re.findall(r'^cargo test .*', (src/'oracle/integrate.sh').read_text(),re.M)],passed=counts('integration.log'))})
assert len(result['rungs']['3']['passed'])>=2 and min(result['rungs']['3']['passed'])>0
(src/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
