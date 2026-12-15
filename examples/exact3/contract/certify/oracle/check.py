"""Recreate the differential suite, then exercise the replacement in isolation."""
import hashlib,json,os,platform,re,shlex,shutil,subprocess,sys
from pathlib import Path
root=Path.cwd()
p=root.name
prefix={'certify':'cc','validate':'vl'}[p]
tree=Path(os.environ['RUST_TREE'])
target=Path(os.environ['CARGO_TARGET_DIR'])
d=target/('port-'+p)
d.mkdir(parents=True,exist_ok=True)
laser=os.environ['LASER']
bench=sys.argv[1:]==['bench']
def identify(*args):
    return subprocess.check_output(args, text=True).strip()

compiler_root=Path(laser).resolve().parent
report=dict(host=platform.platform(),
    compiler=identify('git','-C',str(compiler_root),'rev-parse','HEAD'),
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
    rust=os.environ['EXACT3_PIN'],rustc=identify('rustc','--version'),
    cargo=identify('cargo','--version'),rungs={str(i):dict(commands=[]) for i in range(1,4)})
one,two,three=report['rungs'].values()
def save():
    if not bench:(root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
def run(stage,*cmd,cwd=d,log=None,allow=False):
    cmd=list(map(str,cmd))
    command=shlex.join(cmd).replace(laser,'$LASER').replace(str(root),'$PORT').replace(str(d),'$BUILD').replace(str(target),'$TARGET')
    print(command,flush=True)
    r=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    item=dict(command=command,status=r.returncode)
    if log:(d/log).write_text(r.stdout)
    stage['commands'].append(item)
    if r.returncode and not allow:
        item['error']=r.stdout[-1300:]
        save()
        sys.exit(item['error'])
    return r
def stats(msg):
    totals=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',msg)
    return dict(passed=sum(int(x) for x,y,z in totals),failed=sum(int(y) for x,y,z in totals),
        ignored=sum(int(z) for x,y,z in totals),failures=re.findall(r'^test (.*?) \.\.\. FAILED$',msg,re.M))
files=(root/'sources.txt').read_text().split()
src='\n'.join((root/(f+'.lsrk')).read_text().replace('from "fields.lsrk" import base_Decimal, base_Width\n','').expandtabs(2) for f in files)
symbols=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',src,re.M)
assert len(symbols)==len(set(symbols))
lib=prefix+'.lsrk'
(d/lib).write_text(src)
one['source_sha256']=hashlib.sha256(src.encode()).hexdigest()
for arch in ['native64','wasm32']:
    if bench:break
    msg=run(one,laser,'verify',lib,'--lean','--target='+arch,log=arch+'.log').stdout
    passed,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',msg).groups())
    one[arch]=dict(approved=passed,residual=total-passed)
run(one,laser,'build',lib,'--release','--lean','--target=native64','--emit-abi','.','--static-lib','lib'+prefix+'.a',log='native.log')
save()
stock=d/'stock'
if not stock.exists():shutil.copytree(tree,stock,symlinks=True)
crate=stock/'contract'/p
examples=crate/'examples'
examples.mkdir(exist_ok=True)
test=next((tree/'contract'/p/'tests').glob('*.rs')).read_text()
if p=='validate':
    (examples/'fixture.inc').write_text(test.split('#[test]')[0].replace('//!','//'))
else:
    for i,fixture in enumerate(re.findall(r'r#"(.*?)"#;',test,re.S)):
        (examples/f'fixture{i}.txt').write_text(fixture)
    (examples/'bogus.inc').write_text('{'+test.split('let bogus = ')[1].split('let err =')[0].strip().rstrip(';')+'}')
    (crate/'Cargo.toml').write_text((tree/'contract'/p/'Cargo.toml').read_text()+'\n[dev-dependencies]\nserde_json="1"\n')
    lock=(tree/'Cargo.lock').read_text()
    i=lock.index(' "serde",',lock.index('name = "contract-certify"'))
    (stock/'Cargo.lock').write_text(lock[:i]+' "serde_json",\n'+lock[i:])
if bench:
    run(three,'python3',root/'oracle/adapter/run.py','prepare')
    for kind,workspace in [('rust',stock),('k',d/'integration')]:
        path=workspace/'contract'/p/'examples'
        path.mkdir(exist_ok=True)
        for f in examples.glob('fixture*'):
            if path!=examples:shutil.copy(f,path)
        shutil.copy(root/'oracle/bench.rs',path/'timing.rs')
        run(two,'cargo','build','--release','--offline','--locked','-p','contract-'+p,'--example','timing',cwd=workspace)
        shutil.copy(target/'release/examples/timing',d/kind)
    rows=['round,arm,elapsed_ns,peak_rss_kib']
    answer=None
    for i in range(7):
        for kind in (['rust','k'] if i%2==0 else ['k','rust']):
            msg=run(two,'time','-f','%M','./'+kind).stdout.splitlines()
            if answer is None:answer=msg[0]
            assert answer==msg[0]
            rows.append(f'{i},{kind},{msg[-2]},{msg[-1]}')
    print('\n'.join(rows))
    (root/'oracle/bench.csv').write_text('\n'.join(rows)+'\n')
    sys.exit(0)
shutil.copy(root/'oracle/main.rs',examples/'harvest.rs')
shutil.copy(root/'oracle/adapter/project.rs',examples/'project.inc')
two['reference']=stats(run(two,'cargo','test','--offline','--locked','-p','contract-'+p,'--tests',cwd=stock,log='original.log').stdout)
run(two,'cargo','build','--offline','--locked','-p','contract-'+p,'--example','harvest',cwd=stock)
v=run(two,target/'debug/examples/harvest',log='vectors.txt').stdout
(root/'oracle/vectors.txt').write_text(v)
two['vectors_sha256']=hashlib.sha256(v.encode()).hexdigest()
n=len(v.splitlines())
run(one,laser,'build',lib,'--target=wasm32','--release','--lean','-o',prefix+'.wasm',log='wasm.log')
run(two,'node',root/'oracle/wasm.js',prefix)
two['wasm']=n
save()
run(two,'python3',root/'oracle/replay.py',prefix)
private=root/'oracle/private.lsrk'
test_count=n+src.count('pub fn test_')
if private.exists():
    with (d/'vectors.lsrk').open('a') as out:
        out.write('\n'+private.read_text().expandtabs(2))
    test_count+=private.read_text().count('pub fn test_')
msg=run(two,laser,'test','vectors.lsrk','--target=native64',log='test.log').stdout
assert f'{test_count}/{test_count} passed' in msg
two['three_arm_vectors']=n
two['tests']=msg.strip()
save()
msg=run(two,'python3',root/'oracle/replay.py',prefix,root/'oracle/seeds.json',log='mutations.log').stdout
two['native']=n
two['workspace_probes']=n*10
two['mutations']=msg.splitlines()[1:]
assert len(two['mutations'])==len(json.loads((root/'oracle/seeds.json').read_text()))
save()
for variant in ['adapter','stock']:
    r=run(three,'python3',root/'oracle/adapter/run.py',variant,log=variant+'.log',allow=True)
    before,_,after=r.stdout.partition('cargo test --no-fail-fast -p exact-session-verify')
    result=stats(after)
    if variant=='adapter':three['crate']=stats(before)
    if variant=='adapter' and 'public vectors via Rust adapter' in before:
        three['public_vectors']=int(re.search(r'(\d+) public vectors via Rust adapter',before).group(1))
    three[variant]=result
    three[variant]['cargo_commands']=re.findall('^cargo .+$',r.stdout,re.M)
    if r.returncode:
        result['diagnostics']=[m[:1500] for m in re.findall(r"thread '[^\n]+panicked at .*?(?=\n\n|\nfailures:)",r.stdout,re.S)]
        if not result['failed']:result['error']=r.stdout[-1500:]
    print(variant,result['passed'],result['failed'],result['ignored'])
    save()
    if not r.returncode or variant=='stock':break
three['passed_all']=three['commands'][0]['status']==0 and three['adapter']['passed']>0
save()
if not three['passed_all']:sys.exit('Dependent suite failed. See evidence.json for the failures and stock control.')
