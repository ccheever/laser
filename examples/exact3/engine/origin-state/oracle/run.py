import json,os,platform,re,shutil,subprocess,sys
from pathlib import Path
S=Path(os.environ['S'])
R=Path(os.environ['R'])
O=Path('oracle')
ref=S/'ref'
laser=os.environ['LASER']
evidence=dict(host=platform.platform(),commands=[],**{p: (Path(os.environ['KPORT'])/(p+'-pin')).read_text().strip() for p in ['exact3','compiler']})
def run(cmd, cwd='.',reject=False):
    print(cmd,flush=True)
    job=subprocess.run(cmd.split(),cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    log=job.stdout
    print(log[-900:],flush=True)
    evidence['commands'].append(dict(cmd=cmd.replace(laser,'$LASER').replace(str(S),'$S'),cwd=str(cwd).replace(str(S),'$S'),exit=job.returncode))
    if reject:
        assert job.returncode and ('FAIL' in log or 'failed' in log),log
    elif job.returncode:
        (S/'failure.log').write_text(log)
        raise SystemExit(job.returncode)
    return log
for f in ['Cargo.lock','Cargo.toml','harvest.rs']:
    shutil.copy(O/f,ref)
if sys.argv[1:]==['bench']:
    for f in ['bench.rs','wall.txt']: shutil.copy(O/f,ref)
    run(f'{laser} build time.lsrk --release --lean --emit-abi {S}/time --static-lib {S}/time/libtime.a')
    run(f'cargo rustc --release --offline --locked --bin bench -- -L {S}/time -lstatic=time',ref)
    sys.exit(subprocess.call([os.environ['CARGO_TARGET_DIR']+'/release/bench']))
stock=run('cargo test --lib --offline --locked',ref)
evidence['stock']=int(re.search(r'(\d+) passed',stock)[1])
wall=run('cargo run --offline --locked --quiet --bin harvest',ref)
assert wall==(O/'wall.txt').read_text()
cases=wall.splitlines()
tests='\npub fn test_os_wall() -> bool:\n'
for line in cases:
    t,z,v=line.split()
    tests+=f'\tif os_wall(epoch: {t}, offset: {z})!={["false","true"][int(v)]}: return false\n'
tests+='\treturn true\n'
src=Path('time.lsrk').read_text()
(S/'os.lsrk').write_text(src)
(S/'tests.lsrk').write_text(src+tests)
(S/'bad.lsrk').write_text(src.replace('z<=1080.0','z<1080.0')+tests)
run(f'{laser} test {S}/tests.lsrk')
run(f'{laser} test {S}/bad.lsrk',reject=True)
lean=json.loads(run(f'{laser} verify --lean {S}/os.lsrk --json'))
assert lean['lean_certify_ok']
a=lean['lean_approved_sites']
evidence.update(lean_approved=a,residual=lean['lean_total_sites']-a,vectors=len(cases),mutations=1)
from join import state
(S/'state.lsrk').write_text(state())
proof=json.loads(run(f'{laser} verify --lean {S}/state.lsrk --json'))
assert proof['ok'] and proof['lean_certify_ok']
a=proof['lean_approved_sites']
evidence.update(state=dict(lean_approved=a,residual=proof['lean_total_sites']-a))
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
