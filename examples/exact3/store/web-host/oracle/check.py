from pathlib import Path
from replay import program
from collections import Counter
import json, os, platform, re, shutil, subprocess, sys

env = os.environ
root = Path.cwd()
rust = Path(env['RUST_TREE']).resolve()
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'web_host_check'
work.mkdir(exist_ok=True, parents=True)
laser = env['LASER']
commands = []
def run(*args, cwd=None, refuse=False):
    args = list(map(str,args))
    print(Path(args[0]).name, args[1:3],flush=True)
    p = subprocess.run(args,cwd=cwd or work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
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
source,tests=program()
for file in Path('order').read_text().split():
    if file.startswith('vendor/'):
        original=Path('..')/file[7:]
        if file.endswith('web/crc.lsrk'):original=Path('../web/A/crc.lsrk')
        assert original.read_bytes()==Path(file).read_bytes(),file
(work/'host.lsrk').write_text(source)
native=run(laser,'build','host.lsrk','--release','--lean','--static-lib','libwh.a','--emit-abi','abi')
approved,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',native).groups())
assert env['K_PIN'][:12] in (work/'abi/host.rs').read_text().splitlines()[0]
if 'bench' in sys.argv:
    shutil.copy(root/'oracle/bench.rs',work)
    run('rustc',*libs,'bench.rs','-L.','-lstatic=wh','-o','bench')
    raw=run('./bench')
    print('rate x 1000000, checksum Rust_ns K_ns\n'+raw)
    (root/'oracle/bench.txt').write_text(raw)
    sys.exit()
run(laser,'build','host.lsrk','--release','--lean','--target=wasm32','-o','host.wasm')
shutil.copy(root/'oracle/trace.rs',work)
def trace(extra):
    run('rustc',*libs,'--test','trace.rs',*extra,'-o','trace')
    data=run('./trace','--exact','record')
    assert '1 passed' in data
    observed=(work/'trace.out').read_text()
    assert observed==(root/'oracle/trace.txt').read_text()
    return dict(Counter(row[0] for row in observed.splitlines()))
traces=trace([])
(work/'cases.lsrk').write_text(source+tests)
count=replay('cases.lsrk')
# Each fault has its own witness. Compile the disjoint mutations together.
faults=[
    ('return 10+size','return 11+size','wh_rate'),
    ('if owed and not light: return 1','if owed and not light: return 2','wh_debt'),
    ('if pos!=data.len: return 7','if pos!=data.len: return 0','wh_packet'),
    ('c[1]-(j[2]%4096)','c[1]-(j[2]%4095)','wh_file_trace'),
    ('if code== -3: return SFL_NO_SPACE','if code== -3: return SFL_HOST','wh_worker_codes'),
    ('return length<=67108864','return length<67108864','wh_wire')]
bad=source
for old,new,_ in faults:
    assert bad.count(old)==1,old
    bad=bad.replace(old,new)
(work/'fault.lsrk').write_text(bad+tests)
failure=json.loads(run(laser,'test','fault.lsrk','--json',refuse=True))
misses=[t['name'] for t in failure['entries'][0]['tests'] if t['status']=='failed']
for _,_,witness in faults:assert any(t.startswith('test_'+witness) for t in misses),misses
exec((root/'oracle/wasm.py').read_text())
wasm()
worker=json.loads(run('node',root/'oracle/worker.mjs'))
exec((root/'oracle/integrate.py').read_text())
build_tests()
link=['--extern','kbridge=libkbridge.rlib','-L.','-lstatic=wh']
assert trace(link)==traces
shutil.copy(rust/'store/web-host/src/packet.rs',work/'original.rs')
shutil.copy(root/"oracle/generate.rs", work)
run('rustc',*libs,'generate.rs',*link,'-o','generate')
generated=json.loads(run('./generate'))
assert min(generated['inputs'])>=1000000
suites={}
for exe in ['web_tests','reader_tests']:
    suites[exe]=suite(exe)
report=dict(host=platform.platform(),rustc=run('rustc','--version').strip(),rust=env['EXACT3_PIN'],compiler=env['K_PIN'],
            rung1=dict(approved=approved,residual=total-approved,wasm_bytes=(work/'host.wasm').stat().st_size),
            rung2=dict(tests=count,rate_vectors=len(rates),trace=traces,mutant_witnesses=[x[2] for x in faults],packets=generated,wasm=worker),
            rung3=suites,commands=commands)
print(report['rung1'],report['rung2'],flush=True)
(work/'regular.json').write_text(json.dumps(report,indent=2)+'\n')
for exe in ['web_tests','reader_tests']:
    suites[exe+'_hourly']=suite(exe,True)
    assert suites[exe+'_hourly']['passed']==suites[exe]['ignored']
(root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
