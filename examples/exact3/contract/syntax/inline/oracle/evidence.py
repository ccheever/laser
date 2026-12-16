import hashlib,json,os,platform,re,subprocess
from pathlib import Path
laser=os.environ['LASER']
def output(*args):
    return subprocess.check_output(args,text=True).strip()
def read(name):return Path(name).read_text()
def tests(path):
    result=json.loads(read(path+'.json'))
    assert len(result['entries'])==1
    assert result['entries'][0]['status']=='complete' and result['entries'][0]['path']==path+'.lsrk'
    assert result['passed']==len(result['entries'][0]['tests']) and result['passed']>0
    return result
Path('cases.json').write_text(read('parity.json'))
r=tests('cases')
assert r['ok']
detected=output(laser,'--version')
assert 'git='+os.environ['K_PIN'] in detected
approved,total,residual=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',read('native.log')).groups())
assert approved+residual==total
assert f'{approved}/{total} sites Lean-certified' in read('verify.log')
assert f'LEAN {approved}/{total}' in read('wasm.log')
seeds=[]
for j,(before,after) in enumerate([('dst[name.len]=35','dst[name.len]=36'),('dst[name.len]=64','dst[name.len]=63')]):
    src=read('cases.lsrk')
    assert src.count(before)==1
    name=f'seed{j}'
    Path(name+'.lsrk').write_text(src.replace(before,after))
    with open(name+'.json','w') as f:
        p=subprocess.run([laser,'test',name+'.lsrk','--json'],stdout=f)
    assert p.returncode==1
    bad=json.loads(read(name+'.json'))
    assert not bad['ok'] and bad['failed']>0 and bad['entries'][0]['status']=='complete'
    seeds.append([before,after,bad['failed']])
data=dict(compiler=detected,exact3=os.environ['EXACT3_PIN'],rustc=output('rustc','--version'),
    host=[platform.system(),platform.release(),platform.machine()],
    source_sha256=hashlib.sha256(Path('lib.lsrk').read_bytes()).hexdigest(),
    rung1=dict(commands=['laser verify graph.lsrk --lean','laser verify lib.lsrk --lean','laser build lib.lsrk --release --lean --target=native64','laser build lib.lsrk --release --lean --target=wasm32'],approved=approved,total=total,residual=residual),
    rung2=dict(commands=['python3 oracle/stock.py','laser test cases.lsrk --json','node oracle/wasm.js','laser test seedN.lsrk --json'],names=len(read('names.txt').splitlines()),passed=r['passed'],wasm=int(read('wasm.count')),seeds=seeds))
Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
print(data)
