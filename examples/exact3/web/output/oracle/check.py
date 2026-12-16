import json, os, platform, subprocess, sys, re
from pathlib import Path as P
from stage import stage
from replay import tests
from reference import harvest
from adapter.tree import prepare
from adapter.install import install
from adapter import contract,bootstrap
env=os.environ
work=P(env['TMPDIR'])
laser=env['LASER']
mode=sys.argv[1]
parent=P(env.get('WEB_OUTPUT_PARENT','..'))
report=dict(host=platform.platform(),compiler=env['K_PIN'],reference=env['EXACT3_PIN'],commands=[])
def run(*cmd,cwd=None):
    line=' '.join(map(str,cmd)).replace(str(work),'$TMPDIR').replace(laser,'$LASER')
    report['commands'].append(line)
    print(line,flush=True)
    r=subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE)
    if r.returncode:
        print(r.stdout[:1500],r.stdout[-2000:])
        r.check_returncode()
    return r.stdout
report['rustc']=run('rustc','--version').strip()
if mode in ('record','check','bench'):
    tree=prepare(P(env['RUST_TREE']),work)
    harvest(run,work,P(env['RUST_TREE'])/'web/src',mode=='record')
    report['unicode']='all scalar mappings compared'
src=stage(work,parent)
(work/'replay.lsrk').write_text(src+'\n'+'\n'.join(tests(report)))
r=json.loads(run(laser,'test',work/'replay.lsrk','--native-timeout-ms','3600000','--json'))
print(str(r)[:650],flush=True)
assert r['ok'] and r['passed']>=report['vectors'] and not r['fuel_exhausted']
assert r['test_report_version']==2 and len(r['entries'])==1
entry=r['entries'][0]
assert entry['status']=='complete' and P(entry['path']).name=='replay.lsrk'
assert len(entry['tests'])==r['passed'] and all(t['status']=='passed' for t in entry['tests'])
entry['path']='$TMPDIR/replay.lsrk'
report['test']=r
if mode=='replay':sys.exit()
for target in ['native64','wasm32']:
    args=['--static-lib',work/'liboutput.a','--emit-abi',work] if target=='native64' else ['--target=wasm32','-o',work/'output.wasm']
    log=run(laser,'build',work/'output.lsrk','--lean','--release',*args)
    print(log[:230])
    a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    report[target]=dict(approved=a,residual=t-a)
wasm=(work/'replay.lsrk').read_text().replace('pub fn test_web_', '@export_abi\npub fn test_web_')
(work/'webtests.lsrk').write_text(wasm)
run(laser,'build',work/'webtests.lsrk','--lean','--release','--target=wasm32','-o',work/'webtests.wasm')
report['wasm_passed']=int(run('node','oracle/wasm.cjs',work/'webtests.wasm'))
assert report['wasm_passed']==r['passed']
from supplement import native,prior,verify_trace
if mode in ('check','record'):
    native(work,report)
    from skip import bypass
    report["refused_bypasses"]=bypass(work)
    report["commands"].append("python3 -B oracle/skip.py")
if mode=='bench':
    from bench import benchmark
    benchmark(run,work,report)
    sys.exit(0)
elif mode=='check':
    (work/'standalone.json').write_text(json.dumps(report,indent=2)+'\n')
    from integration import integrate
    contract.build(work)
    bootstrap.build(work)
    install(tree,P(env['RUST_TREE']),work)
    contract.install_cli(tree,P(env['RUST_TREE']),work)
    bootstrap.install_bootstrap(tree,P(env['RUST_TREE']),work)
    report['dependencies']=['contract/cli agent', 'delivery startup', 'trust']
    report['commands'].append('python3 -B oracle/adapter/contract.py && python3 -B oracle/adapter/bootstrap.py')
    from concurrent.futures import ThreadPoolExecutor
    import sweep,join_check
    report['joined']=join_check.verify(work)
    report['commands'].append('python3 -B oracle/join_check.py')
    with ThreadPoolExecutor(max_workers=1) as pool:
        mutations=pool.submit(sweep.run,work,sweep.files)
        integrate(tree,work,report)
        report['mutations']=mutations.result()
    prior(report)
    traced=verify_trace(report)
    import gate
    same_failures=gate.gate(P(env['RUST_TREE']),work,report)
    passed=traced and same_failures
    report['trace_ok']=traced
    # Rung 3 needs every suite to pass outright; the gate only proves K adds no failure.
    report["rung3"]=passed and all(r['exit']==0 for r in report['integrated'].values())
    report['commands'].append('python3 -B oracle/sweep.py')
destination=P('evidence.json') if mode=='check' else work/'standalone.json'
destination.write_text(json.dumps(report,indent=2)+'\n')

if mode=='check':
    assert passed and not report['mutations']['unexplained'], 'see evidence.json and captured failures'
