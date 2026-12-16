from pathlib import Path
import collections,json,os,platform,re,subprocess
def read(name):return Path(name).read_text()
def run(*args):return subprocess.check_output(args,text=True).strip()
def arm(name):
    a=json.loads(read(name+'.json'))
    assert not a['entry_errors'] and not a['fuel_exhausted'] and len(a['arms'])==3
    e,=a['entries']
    assert e['path']==name.replace('test','cases')+'.lsrk' and e['status']=='complete'
    assert a['ok']==(name=='test') and a['passed']+a['failed']==len(e['tests'])>0
    return a
test=arm("test")
assert arm('fault')['failed']>0
approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',read('verify.log')).groups())
version=run(os.environ["LASER"],"--version")
pin=re.search(r'git=(\w+)',version)[1]
assert pin==os.environ['LASER_PIN']
counts=collections.Counter(x.split('\t')[0] for x in read("vectors.tsv").splitlines())
report=dict(compiler=pin,exact3=os.environ["EXACT3_PIN"],rustc=run("rustc","--version"),host=platform.platform(),
 rung1=dict(command="laser verify graph.lsrk --lean and release builds native64, wasm32",approved=approved,residual=total-approved),
 rung2=dict(command="laser test cases.lsrk --json --pilot-fuel 200000000",arms=test["arms"],tests=test["passed"],harvest=counts,mutations=["prefix comparison"]))
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
