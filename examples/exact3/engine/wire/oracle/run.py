"""One reproducible run per crate. Publish only completed evidence rungs."""
import hashlib,json,os,platform,re,subprocess,sys
from pathlib import Path

name=sys.argv[1]
bench=sys.argv[2:]==['bench']
driver=Path(__file__).resolve().parent
lane=Path(os.environ['LANE_ROOT'])
pins=Path(os.environ['KPORT'])
work=lane/'scratch'/name
work.mkdir(exist_ok=True,parents=True)
os.environ.update(TMPDIR=str(lane/'scratch'),CARGO_HOME=str(lane/'scratch/cargo-home'))
evidence=dict(rust_pin=(pins/'exact3-pin').read_text().strip(),
              compiler_pin=(pins/'compiler-pin').read_text().strip(),
              host=platform.system()+' '+platform.release()+' '+platform.machine(),rungs={})
dest=Path('evidence.json')
def publish():
    if not bench: dest.write_text(json.dumps(evidence,indent=2)+'\n')
def run(*args):
    cmd=list(map(str,args))
    print('+',*cmd,flush=True)
    r=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if r.returncode:
        print(r.stdout[-2000:])
        (work/'failure.log').write_text(r.stdout)
        evidence['failure']=dict(command=[x.replace(str(lane),'$LANE_ROOT') for x in cmd],output=r.stdout[-2000:].replace(str(lane),'$LANE_ROOT'))
        if name=='op' and 'integrate.sh' in cmd[1]:
            for mode in ['adapter','control']:
                log=work/(mode+'.log')
                if log.exists() and 'Rust control exit' in r.stdout:
                    evidence['failure'][mode]=[re.sub(r'; finished in [^ ]+s','',line) for line in log.read_text().splitlines() if line.startswith(('Running ','test result:','Failed tests:'))]
        publish()
        sys.exit(r.returncode)
    print(r.stdout[-600:],flush=True)
    return r.stdout
def sub(script,*args):
    return run("bash",driver/script,*args)
def counts(module):
    d=work.parent/module
    result={}
    for target in ('native64','wasm32'):
        data=json.loads((d/(target+'.json')).read_text())
        assert data['ok'] and data['lean_certify_ok']
        n=data['lean_approved_sites']
        result[target]=dict(approved=n,residual=data['lean_total_sites']-n)
    tests=json.loads((d/'tests.log').read_text())
    assert tests['ok'] and tests['passed'] and len(tests['arms'])==3
    result['tests']=tests['passed']
    result['arms']=tests['arms']
    result['wasm_tests']=int(re.search(r'(\d+) Wasm tests passed',(d/'wasm.log').read_text())[1])
    assert result['tests']==result['wasm_tests']
    return result
publish()
sub('record.sh',name)
run('bash','oracle/build.sh')
modules=[name]+(['generator'] if name=='wire' else [])
evidence['rungs']['1']=dict(commands=['bash oracle/build.sh','laser verify --lean --target={native64,wasm32}','laser build --release --lean --target={native64,wasm32}'],modules={m:counts(m) for m in modules})
publish()
extra=sub('compare.sh',name)
if bench:
    sub('measure.sh',name)
    sys.exit(0)
commands=['bash $driver/record.sh '+name,'laser test --target=native64 --json','node $driver/wasm.js','bash $driver/compare.sh '+name]
if name=='wire':
    (work.parent/'generator/page.mjs').write_bytes(Path('oracle/page.mjs').read_bytes())
    subprocess.run(['bun','../generator/page.mjs'],cwd=work,check=True)
    commands.append('bun ../generator/page.mjs')
mutations=0
for m in modules:
    log=run("python3",driver/'mutate.py',m)
    commands.append('python3 $driver/mutate.py '+m)
    mutations+=log.count(' => ')
v=(work/'vectors.lsrk').read_bytes()
evidence['rungs']['2']=dict(commands=commands,vectors=v.count(b'return false'),sha256=hashlib.sha256(v).hexdigest(),mutations=mutations,native=[line for line in extra.splitlines() if 'matched' in line])
publish()
if Path('oracle/adapter/install.py').exists() or name=='stdlib':
    result=sub('integrate.sh',name)
    (work/'integrated.log').write_text(result)
    suites=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',result)
    assert suites and all(int(v[1])==0 for v in suites)
    evidence['rungs']['3']=dict(commands=['bash $driver/integrate.sh '+name],passed=sum(int(v[0]) for v in suites),ignored=sum(int(v[2]) for v in suites),suites=[re.sub(r'; finished in [^ ]+s','',s.strip().replace(str(lane),'$LANE_ROOT')) for s in result.splitlines() if 'Running ' in s or 'test result:' in s or 'Doc-tests ' in s])
    publish()
