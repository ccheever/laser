"""Reproduce the Rust vectors before building the K implementation."""
from pathlib import Path
import hashlib,json,os,platform,re,shlex,shutil,subprocess,sys

root=Path.cwd()
rust_tree=Path(os.environ['RUST_TREE'])
def pin(name,key):
    if 'KPORT' in os.environ:
        path=Path(os.environ['KPORT'])/name
        if path.exists():return path.read_text().strip()
    return os.environ[key]
p='sv'
d=Path(os.environ['CARGO_TARGET_DIR'])/'exact3-oracles'/p
d.mkdir(parents=True,exist_ok=True)
laser=os.environ['LASER']
exe=os.environ['CARGO_TARGET_DIR']+'/release/'+p+'-oracle'
bench=sys.argv[1:]==['bench']
# The CLI's generated C may say "git unknown". Query the checkout
# containing the executable and also identify the binary itself.
binary=Path(shutil.which(laser)).resolve()
revision=subprocess.run(['git','-C',str(binary.parent),'rev-parse','HEAD'],
                        capture_output=True,text=True)
compiler=revision.stdout.strip() if revision.returncode==0 else pin('compiler-pin','K_PIN')
report={'compiler':compiler,
        'compiler_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),
        'rust':pin('exact3-pin','EXACT3_PIN'),'host':platform.platform(),
        'rustc':subprocess.check_output(['rustc','--version'],text=True).strip(),
        'rungs':{str(i):{'commands':[]} for i in range(1,4)}}
def record():
    if not bench:
        data=json.dumps(report,indent=2)
        for path,var in [(root,'CRATE'),(rust_tree,'RUST_TREE'),(Path(laser),'LASER'),
                         (Path(os.environ['CARGO_TARGET_DIR']),'CARGO_TARGET_DIR')]:
            data=data.replace(str(path),'$'+var)
        (root/'evidence.json').write_text(data+'\n')

def run(level,*cmd,where=d,inp=None,out=None):
    command=shlex.join(cmd)
    print(command,flush=True)
    entry={'command':command,'cwd':str(where)}
    report['rungs'][str(level)]['commands'].append(entry)
    result=subprocess.run(cmd,cwd=where,input=(d/inp).read_bytes() if inp else None,
                          stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    entry['status']=result.returncode
    msg=result.stdout.decode(errors='replace')
    errors=result.stderr.decode(errors='replace')
    if inp:entry['input']=inp
    if out:
        (d/out).write_text(msg)
        entry['output']=out
    elif msg:print(msg[:800])
    if errors:print(errors[-1000:])
    if level==3 and out in ('integration.log','stock.log'):
        totals=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',msg)
        entry['suites']=[dict(zip(['passed','failed','ignored'],map(int,row))) for row in totals]
        entry['passed']=sum(int(row[0]) for row in totals)
        entry['failed']=sum(int(row[1]) for row in totals)
        entry['ignored']=sum(int(row[2]) for row in totals)
        entry['cargo_commands']=[line for line in msg.splitlines() if line.startswith('cargo ')]
        entry['failures']=[line for line in msg.splitlines() if ' ... FAILED' in line]
        if result.returncode:
            entry['diagnostic']=msg[-1400:]
            record()
            if out=='integration.log' and entry['failed']:
                run(3,'python3',str(root/'oracle/adapter/stock.py'),out='stock.log')
    if out=='stock.log':
        primary=report['rungs']['3']['commands'][0]['failures']
        entry['same_failures']=sorted(primary)==sorted(entry['failures'])
        record()
    if result.returncode:
        entry['failure']=(msg[-1500:]+errors[-1500:])
        record()
        raise SystemExit(result.returncode)
    return msg+errors

for f in (root/'oracle').iterdir():
    if f.is_file():shutil.copy(f,d/f.name)
# Cargo must find the real workspace manifest for inherited settings.
manifest=d/'Cargo.toml'
manifest.write_text(manifest.read_text().replace('reference/',json.dumps(str(rust_tree))[1:-1]+'/'))
files='types json writer evidence names walk receipt game session'.split()
src=p+'.lsrk'
(d/src).write_text('\n'.join((root/(f+'.lsrk')).read_text() for f in files))
report['source_sha256']=hashlib.sha256((d/src).read_bytes()).hexdigest()
if sys.argv[1:]==['stock']:
    saved=json.loads((root/'evidence.json').read_text())
    for key in ['compiler','rust','source_sha256','host']:
        assert saved[key]==report[key]
    report=saved
    report['rungs']['3']['commands']=report['rungs']['3']['commands'][:1]
    run(3,'python3',str(root/'oracle/adapter/stock.py'),out='stock.log')
    sys.exit(0)
cargo=['cargo','rustc','--release','--offline','--locked']
if not bench:
    rust=run(2,'cargo','test','--offline','--locked','--release','-p','exact-session-verify-api',where=rust_tree,out='rust.log')
    report['rungs']['2']['original_tests']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',rust)))
    run(2,'python3','cases.py',out='cases.jsonl')
    run(2,*cargo,'--','--cfg','harvest')
    run(2,exe,inp='cases.jsonl',out='answers.jsonl')
    if p=='sv':
        run(2,'python3','extended.py',out='extended.jsonl')
        run(2,exe,inp='extended.jsonl',out='extra-answers.jsonl')
    for f in ['cases.jsonl','answers.jsonl']:
        report[f]=hashlib.sha256((d/f).read_bytes()).hexdigest()
    # Compare bytes so escaped text, key order and integers survive unchanged.
    inputs=(d/'cases.jsonl').read_bytes().splitlines()
    answers=(d/'answers.jsonl').read_bytes().splitlines()
    paired=b''.join(b'['+x+b','+y+b']\n' for x,y in zip(inputs,answers,strict=True))
    assert paired==(root/'oracle/vectors.jsonl').read_bytes(), 'pinned Rust vectors changed'
    report['rungs']['2']['snapshot_vectors']=len(inputs)
    for target in ['native64','wasm32']:
        msg=run(1,laser,'verify',src,'--lean','--target='+target,out='verify-'+target+'.log')
        n,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',msg).groups())
        report['rungs']['1'][target]={'approved':n,'residual':total-n}
else:
    run(2,'python3','cases.py',out='cases.jsonl')
run(1,laser,'build',src,'--release','--lean','--target=native64','--emit-abi','.','--static-lib','lib'+p+'.a',out='build.log')
run(2,*cargo,'--','-L',str(d),'-l','static='+p)
if bench:
    run(2,'python3','bench.py')
    sys.exit(0)
extra=run(2,exe,'slice')
report['rungs']['2']['walks']=int(re.search(r'(\d+) evidence comparisons',extra)[1])
run(2,exe,inp='cases.jsonl',out='native.jsonl')
assert (d/'native.jsonl').read_bytes()==(d/'answers.jsonl').read_bytes()
count=len((d/'cases.jsonl').read_bytes().splitlines())
report['rungs']['2']['native64']=count
if p=='sv':
    run(2,exe,inp='extended.jsonl',out='extra-native.jsonl')
    assert (d/'extra-native.jsonl').read_bytes()==(d/'extra-answers.jsonl').read_bytes()
    report['rungs']['2']['extended_native']=len((d/'extended.jsonl').read_bytes().splitlines())
if shutil.which('wasm-ld') and shutil.which('node'):
    run(1,laser,'build',src,'--release','--lean','--target=wasm32','-o',p+'.wasm')
    run(2,'node','wasm.js')
    if p=='sv':
        run(2,'node','wasm.js','extended.jsonl','extra-answers.jsonl')
        report['rungs']['2']['extended_wasm']=report['rungs']['2']['extended_native']
    report['rungs']['2']['wasm32']=count
else:
    report['rungs']['2']['wasm_skip']='wasm-ld or node unavailable'
record()
run(2,'python3','replays.py',p,str(count))
with (d/'vectors.lsrk').open('a') as dst:
    for module in 'codec_tests expect receipt_tests quadrants receipt_more scope_tests'.split():
        dst.write((root/(module+'.lsrk')).read_text())
msg=run(2,laser,'test','vectors.lsrk','--target=native64',out='test.log')
private=(root/'codec_tests.lsrk').read_text().count('pub fn test_')
total=count+private+10
assert f'{total}/{total} passed' in msg,msg[-800:]
report['rungs']['2']['three_arm_vectors']=count
report['rungs']['2']['private_tests']=private
report['rungs']['2']['preexisting_k_tests']=10
record()
msg=run(2,'python3','mutations.py',out='mutation-results.log')
report['rungs']['2']['mutations_refused']=msg.count('refused at')
assert msg.count('refused at')==len(json.loads((d/'seeds.json').read_text()))
record()
if (root/'oracle/adapter/run.py').exists():
    msg=run(3,'python3',str(root/'oracle/adapter/run.py'),out='integration.log')
    report['rungs']['3']['passed']=report['rungs']['3']['commands'][0]['passed']
    record()
print(json.dumps(report['rungs']['2']|{'commands':[]}))
