from pathlib import Path
import json,os,platform,re,csv,hashlib
s=Path(os.environ['S'])
def log(name):
    p=s/(name+'.log')
    return p.read_text(errors='replace') if p.exists() else ''
def counts(name):
    m=re.search(r'vectors (\d+) matched (\d+) failed',log(name))
    return {'matched':int(m[1]),'failed':int(m[2])} if m else None
def parity(name):
    m=re.search(r': (\d+)/(\d+) passed',log(name))
    return {'passed':int(m[1]),'total':int(m[2])} if m else None
def lean(name):
    m=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean|LEAN (\d+)/(\d+)',log(name))
    if not m:return None
    a,n=int(m[1] or m[3]),int(m[2] or m[4])
    return dict(approved=a,residual=n-a)
pin=(Path(os.environ['KPORT'])/'compiler-pin').read_text().strip()
r1={'command':'bash oracle/build.sh && laser build location.lsrk --target=wasm32 --release --lean','native64':lean('build'),'wasm32':lean('wasm')}
r2={'commands':['bash oracle/harvest.sh','replay vectors.bin','python3 oracle/three.py sample','laser test location.lsrk --target=native64','node oracle/wasm.js location.wasm','python3 oracle/mutate.py'],'native':counts('native-replay'),'forced':counts('forced-replay'),'three_arm_vectors':parity('three'),'existing_k_tests':parity('test'),'wasm':log('wasm-run').strip(),'mutations_refused':log('mutations').count('REFUSED '),'full_three_arm':False}
data={'rust_pin':'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f','compiler_pin':pin,'host':platform.platform(),'rust_tests':list(map(int,re.findall(r'test result: ok. (\d+) passed',log('rust')))),'rungs':{'1':r1,'2':r2,'3':{'commands':[],'passed':False}},'coverage':dict()}
for r in csv.DictReader(open('coverage.csv')):
    data['coverage'][r['rust_path']]=int(r['rung']) if r1['native64'] else 0
if (s/'vectors.bin').exists():data['vectors_sha256']=hashlib.sha256((s/'vectors.bin').read_bytes()).hexdigest()
Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
