"""One reproducible run per crate. Publish only completed evidence rungs."""
import hashlib,json,os,platform,re,subprocess,sys
from pathlib import Path

name=sys.argv[1]
bench=sys.argv[2:]==['bench']
driver=Path(__file__).resolve().parent
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work=target/'exact3-check'/name
work.mkdir(exist_ok=True,parents=True)
os.environ.update(TMPDIR=str(work.parent), K_WORK=str(work.parent), CARGO_TARGET_DIR=str(target),
                  EXACT3_DIR=str(driver.parents[2]), RUSTUP_TOOLCHAIN="1.100.1")
# Wire's two workspaces have the same relative package path and different
# build.rs files. A shared target lets Cargo reuse one build script for both.
if name=="wire":
    os.environ["CARGO_TARGET_DIR"]=str(work/"cargo-reference")
subprocess.run([sys.executable,driver.parents[2]/"base/refresh.py","vendor/base"],check=True)
if Path("oracle/km-cache.json").is_file():
    subprocess.run([sys.executable,driver/"sweep.py","--verify"],check=True)
if sys.argv[2:]==["k"]:
    sys.exit(subprocess.call(["bash","oracle/build.sh"]))
os.environ["RUST_TREE"]=str(Path(os.environ["RUST_TREE"]).resolve())
if not os.environ.get("CARGO_HOME"):
    os.environ["CARGO_HOME"]=str(Path.home()/".cargo")
rustc=subprocess.check_output(["rustc","-V"],text=True).strip()
if not rustc.startswith("rustc 1.100.1 "): sys.exit("Expected Rust 1.100.1, got "+rustc)
pin=os.environ.get("K_PIN") or os.environ["LASER_PIN"]
evidence=dict(rust_pin=os.environ.get("EXACT3_PIN","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),rustc=rustc,
              compiler_pin=pin,compiler_sha256=hashlib.sha256(Path(os.environ["LASER"]).read_bytes()).hexdigest(),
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
        evidence['failure']=dict(command=[x.replace(str(driver),"$driver").replace(str(target),'$CARGO_TARGET_DIR') for x in cmd],output=r.stdout[-2000:].replace(str(driver),"$driver").replace(str(target),'$CARGO_TARGET_DIR'))
        if name=='op' and 'integrate.sh' in cmd[1]:
            evidence['rejected_bypasses']=re.findall(r'^Rejected bypass of (\w+)',r.stdout,re.M)
            for mode in ['adapter','control']:
                log=work/(mode+'.log')
                if log.exists():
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
    entry,=tests["entries"]
    assert tests["test_report_version"]==2 and tests["entry_errors"]==0
    assert entry["path"]==module+".lsrk" and entry["status"]=="complete"
    assert len(entry["tests"])==tests["passed"] and all(t["status"]=="passed" for t in entry["tests"])
    result['tests']=tests['passed']
    result['arms']=tests['arms']
    if not (d/'wasm.log').exists():
        result['wasm_tests']=None
        return result
    result['wasm_tests']=int(re.search(r'(\d+) Wasm tests passed',(d/'wasm.log').read_text())[1])
    assert result['tests']==result['wasm_tests']
    return result
publish()
sub('record.sh',name)
run('cmp','oracle/vectors.lsrk',work/'vectors.lsrk')
build=run('bash','oracle/build.sh')
if name=='wire':
    evidence['host_input_bytes']=[int(x) for x in re.findall(r'host matched (\d+) input bytes',build)]
    evidence['table_sha256']=hashlib.sha256(Path('oracle/tables.lsrk').read_bytes()).hexdigest()
if name=='stdlib':
    evidence['shared_trial']=dict(file='shared/stdlib_trials.lsrk',
        sha256=hashlib.sha256(Path('shared/stdlib_trials.lsrk').read_bytes()).hexdigest(),
        command='bash oracle/import.sh', consumer=counts('import_trial'))
modules=[name]+(['generator','wide'] if name=='wire' else [])
evidence['rungs']['1']=dict(commands=['bash oracle/build.sh','laser verify --lean --target={native64,wasm32}','laser build --release --lean --target={native64,wasm32}'],modules={m:counts(m) for m in modules})
if any(m["wasm_tests"] is None for m in evidence["rungs"]["1"]["modules"].values()):
    evidence["rungs"]["1"]["commands"][-1]="laser build --release --lean --target=native64"
    evidence["wasm_skip"]="wasm-ld unavailable, verification only"
publish()
extra=sub('compare.sh',name)
if bench:
    sub('measure.sh',name)
    sys.exit(0)
commands=['bash $driver/record.sh '+name,'laser test --target=native64 --json','node $driver/wasm.js','bash $driver/compare.sh '+name]
if "wasm_skip" in evidence: commands.remove("node $driver/wasm.js")
if name=='wire':
    run('cmp','oracle/tables.lsrk',work/'tables.lsrk')
    evidence['table_vectors']=Path('oracle/tables.lsrk').read_text().count('pub fn test_')
    (work.parent/'generator/page.mjs').write_bytes(Path('oracle/page.mjs').read_bytes())
    subprocess.run(['bun','../generator/page.mjs'],cwd=work,check=True)
    commands.append('bun ../generator/page.mjs')
mutations=0
for m in modules:
    log=run("python3",driver/'mutate.py',m)
    commands.append('python3 $driver/mutate.py '+m)
    mutations+=log.count(' => ')
    evidence.setdefault('mutation_inputs',{})[m]=re.search(r'Joined input and edits ([a-f0-9]+)',log)[1]
v=(work/'vectors.lsrk').read_bytes()
evidence['rungs']['2']=dict(commands=commands,vectors=v.count(b'return false'),sha256=hashlib.sha256(v).hexdigest(),mutations=mutations,native=[line for line in extra.splitlines() if 'matched' in line])
publish()
if Path('oracle/adapter/install.py').exists() or name=='stdlib':
    result=sub('integrate.sh',name)
    evidence['rejected_bypasses']=re.findall(r'^Rejected bypass of (\w+)',result,re.M)
    evidence['rejected_discards']=re.findall(r'^Rejected discard of (\w+)',result,re.M)
    evidence['adapter_entries']=int(re.search(r'^Adapter entries (\d+)',result,re.M)[1])
    assert evidence['adapter_entries']==len(evidence['rejected_bypasses'])==len(evidence['rejected_discards'])
    (work/'integrated.log').write_text(result)
    if name=='op':
        evidence['integration_comparison']=json.loads((work/'comparison.json').read_text())
        evidence['integration_comparison']['command']='bash $driver/integrate.sh op'
        publish()
        sys.exit(0)
    suites=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',result)
    assert suites and all(int(v[1])==0 for v in suites)
    evidence['rungs']['3']=dict(commands=['bash $driver/integrate.sh '+name],passed=sum(int(v[0]) for v in suites),ignored=sum(int(v[2]) for v in suites),suites=[re.sub(r'; finished in [^ ]+s','',s.strip().replace(str(target),'$CARGO_TARGET_DIR')) for s in result.splitlines() if 'Running ' in s or 'test result:' in s or 'Doc-tests ' in s])
    publish()
