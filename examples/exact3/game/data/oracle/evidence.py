import hashlib,json,os,platform,re,sys
from pathlib import Path
d=Path(os.environ['S'])
root=Path(os.environ['KPORT'])
def read(f):
    p=d/f
    return p.read_text() if p.exists() else ''
def count(f,pattern):
    return sum(map(int,re.findall(pattern,read(f))))
def pin(file):return (root/file).read_text().strip()
def lean(t):
    v=json.loads(read(t+'.json') or '{}')
    a=v.get('lean_approved_sites',0)
    return dict(approved=a,residual=v.get('lean_total_sites',0)-a,ok=v.get('lean_certify_ok',False))
vectors=json.loads(read('replay.json') or '{}')
report=dict(rust=pin('exact3-pin'),compiler=read('compiler-pin').strip(),host=platform.platform(),command='./check.sh',
            passed=sys.argv[1]=='0',source_sha256=hashlib.sha256((d/'gd.lsrk').read_bytes()).hexdigest(),
            stock=dict(command='cargo test -p exact-game-data --offline --locked',passed=count('stock.log',r'test result: ok. (\d+) passed')),
            rungs={
                '1':dict(commands=['laser verify gd.lsrk --lean --target={native64,wasm32} --json','laser build gd.lsrk --release --lean --target=native64 --emit-abi abi','laser build suite.lsrk --release --lean --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o suite.wasm','node oracle/wasm.mjs'],
                         native64=lean('native64'),wasm32=lean('wasm32'),wasm_tests=count('wasm.log',r'wasm32 (\d+) passed')),
                '2':dict(commands=['bash oracle/vectors.sh','python3 oracle/replay.py','laser test suite.lsrk --target=native64','bash oracle/check.sh','python3 oracle/mutate.py'],
                     vectors=vectors,count=sum(vectors.values()),vector_sha256=hashlib.sha256(read('vectors.txt').encode()).hexdigest(),
                     native_tests=count('test.log',r': (\d+)/\d+ passed'),differential=count('diff.log',r'test result: ok. (\d+) passed'),
                     mutants=len(re.findall('^refused ',read('mutants.log'),re.MULTILINE))),
                '3':dict(commands=['bash oracle/adapter/run.sh','cargo test --offline --locked -p exact-game-data','cargo test --offline --locked -p exact-game-input'],
                         data=count('exact-game-data.log',r'test result: ok. (\d+) passed'),dependent=count('exact-game-input.log',r'test result: ok. (\d+) passed'),
                         scope='runtime Sip, text, Str constructor, numeric Reader/Writer and float clamps only',complete=False),
                '4':dict(commands=[],passed=0)})
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report['rungs']['2']))
