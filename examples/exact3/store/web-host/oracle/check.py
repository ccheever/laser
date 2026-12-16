from pathlib import Path
import json, os, platform, re, shutil, subprocess, sys

env = os.environ
root = Path.cwd()
rust = Path(env['RUST_TREE']).resolve()
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'web_host_check'
work.mkdir(exist_ok=True, parents=True)
laser = env['LASER']
commands = []
def run(*args, cwd=work, refuse=False):
    args = list(map(str,args))
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    commands.append({'cmd':' '.join(args).replace(str(work),'$WORK').replace(str(root),'$ROOT').replace(str(rust),'$RUST_TREE').replace(laser,'$LASER').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'),'exit':p.returncode})
    if bool(p.returncode) != refuse:
        print(p.stdout[-5000:])
        raise SystemExit(f"unexpected exit {p.returncode} from {args}")
    return p.stdout

def libraries(target=None):
    cmd=['cargo','build','--offline','--locked','--release','--message-format=json']
    for name in ('api','web','files','faults','memory'):cmd+=['-p','exact-store-'+name]
    if target:cmd+=['--target',target]
    args=['--edition=2021','-O','-Awarnings']
    if target:args+=['--target',target]
    for line in run(*cmd,cwd=rust).splitlines():
        if not line.startswith('{'):continue
        obj=json.loads(line)
        for lib in obj.get('filenames',[]):
            if lib.endswith('.rlib'):
                args+=['--extern',obj['target']['name']+'='+lib,'-L','dependency='+str(Path(lib).parent)]
    return args

def replay(name):
    result=json.loads(run(laser,'test',name,'--json'))
    assert result['ok'] and result['passed'] and not result['failed']
    assert [(e['path'],e['status']) for e in result['entries']]==[(name,'complete')]
    return result['passed']

def vectors(name):
    shutil.copy(root/'oracle'/f'{name}.rs',work)
    run('rustc',*libs,name+'.rs','-o',name)
    data=run('./'+name)
    path=root/'oracle'/(name+'.txt')
    if '--record' in sys.argv:path.write_text(data)
    assert data==path.read_text(),name
    return data.splitlines()

if (work/'store').exists():shutil.rmtree(work/'store')
shutil.copytree(rust/'store',work/'store')
libs=libraries()
rates=vectors('rate')
source=(root/'rate.lsrk').read_text()
tests='pub fn test_wh_rate() -> bool:\n'+''.join(f'\tif wh_rate({x})!={y}: return false\n' for x,y in map(str.split,rates))+'\treturn true\n'
(work/'host.lsrk').write_text(source)
(work/'cases.lsrk').write_text(source+tests)
count=replay('cases.lsrk')
(work/'fault.lsrk').write_text(source.replace('10+','11+',1)+tests)
failure=json.loads(run(laser,'test','fault.lsrk','--json',refuse=True))
assert failure['failed']>0
native=run(laser,'build','host.lsrk','--release','--lean','--static-lib','libwh.a','--emit-abi','abi')
approved,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',native).groups())
run(laser,'build','host.lsrk','--release','--lean','--target=wasm32','-o','host.wasm')
report=dict(host=platform.platform(),rustc=run('rustc','--version').strip(),rust=env['EXACT3_PIN'],compiler=env['K_PIN'],
            rung1=dict(approved=approved,residual=total-approved,wasm_bytes=(work/'host.wasm').stat().st_size),
            rung2=dict(tests=count,rate_vectors=len(rates),mutants_refused=failure['failed']),commands=commands)
print(report['rung1'],report['rung2'])
(root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
if 'bench' in sys.argv:
    shutil.copy(root/'oracle/bench.rs',work)
    run('rustc',*libs,'bench.rs','-L.','-lstatic=wh','-o','bench')
    raw=run('./bench')
    print('rate x 1000000, checksum Rust_ns K_ns\n'+raw)
    (root/'oracle/bench.txt').write_text(raw)
