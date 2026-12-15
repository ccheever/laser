"""Reproduce the Rust vectors before building the K implementation."""
from pathlib import Path
import hashlib,json,os,platform,re,shlex,shutil,subprocess,sys

root=Path.cwd()
lane=Path(os.environ['LANE_ROOT'])
pins=Path(os.environ['KPORT'])
p='cv'
d=lane/'scratch'/p
d.mkdir(exist_ok=True)
laser=os.environ['LASER']
exe=os.environ['CARGO_TARGET_DIR']+'/release/'+p+'-oracle'
bench=sys.argv[1:]==['bench']
report={'compiler':(pins/'compiler-pin').read_text().strip(),
        'rust':(pins/'exact3-pin').read_text().strip(),'host':platform.platform(),
        'rungs':{str(i):{'commands':[]} for i in range(1,4)}}
def record():
    if not bench:
        (root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')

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
    if level==3 and out=='integration.log':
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
            if p=='sv':
                run(3,'python3',str(root/'oracle/adapter/stock.py'),out='stock.log')
    if result.returncode:
        entry['failure']=(msg[-1500:]+errors[-1500:])
        record()
        raise SystemExit(result.returncode)
    return msg+errors

for f in (root/'oracle').iterdir():
    if f.is_file():shutil.copy(f,d/f.name)
files='types json writer wide schema arith farkas validate'.split()
src=p+'.lsrk'
(d/src).write_text('\n'.join((root/(f+'.lsrk')).read_text() for f in files))
report['source_sha256']=hashlib.sha256((d/src).read_bytes()).hexdigest()
cargo=['cargo','rustc','--release','--offline','--locked']
if not bench:
    rust=run(2,'cargo','test','--offline','--locked','--release','-p','contract-certify-validator',where=lane/'rust',out='rust.log')
    report['rungs']['2']['original_tests']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',rust)))
    run(2,'python3','cases.py',out='cases.jsonl')
    run(2,*cargo,'--','--cfg','harvest')
    run(2,exe,inp='cases.jsonl',out='answers.jsonl')
    if p=='sv':
        run(2,'python3','extended.py',out='extended.jsonl')
        run(2,exe,inp='extended.jsonl',out='extra-answers.jsonl')
    for f in ['cases.jsonl','answers.jsonl']:
        report[f]=hashlib.sha256((d/f).read_bytes()).hexdigest()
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
run(2,exe,inp='cases.jsonl',out='native.jsonl')
assert (d/'native.jsonl').read_bytes()==(d/'answers.jsonl').read_bytes()
count=len((d/'cases.jsonl').read_bytes().splitlines())
report['rungs']['2']['native64']=count
if p=='sv':
    run(2,exe,inp='extended.jsonl',out='extra-native.jsonl')
    assert (d/'extra-native.jsonl').read_bytes()==(d/'extra-answers.jsonl').read_bytes()
    report['rungs']['2']['extended_native']=len((d/'extended.jsonl').read_bytes().splitlines())
run(1,laser,'build',src,'--release','--lean','--target=wasm32','-o',p+'.wasm')
run(2,'node','wasm.js')
if p=='sv':
    run(2,'node','wasm.js','extended.jsonl','extra-answers.jsonl')
    report['rungs']['2']['extended_wasm']=report['rungs']['2']['extended_native']
report['rungs']['2']['wasm32']=count
record()
run(2,'python3','replays.py',p,str(count))
with (d/'vectors.lsrk').open('a') as dst:
    dst.write((root/'codec_tests.lsrk').read_text())
msg=run(2,laser,'test','vectors.lsrk','--target=native64',out='test.log')
assert str(count+1)+'/'+str(count+1)+' passed' in msg,msg[-800:]
report['rungs']['2']['three_arm_vectors']=count
report['rungs']['2']['private_tests']=1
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
