"""Exercise development controllers with simulated host operations."""
from pathlib import Path
import hashlib,json,os,re,shutil,sys
sys.path[:0]=['dev/oracle','oracle','fix/oracle']
import run, batch, devices, runner, sim, command, terminal, watch, route, response, http_cases, asset_cases, live
from module_schema import select
group=Path('dev').resolve()
oracle=group/'oracle'
w=run.work
report=run.report
mode=run.mode

def source():
    header=''
    for mod,*names in (r.split() for r in (group/'imports').read_text().splitlines()):
        header+='from "'+mod+'" import '+', '.join(names)+'\n'
    for file in Path('vendor/base').glob('*.lsrk'):shutil.copy(file,w)
    shutil.copy(group/'vendor/base/ascii.lsrk',w)
    folder=Path(os.environ.get('KMUTATE_ROOT','.'))/'dev'
    return header+select(group/'vendor/contract_surface')[1]+'\n'+select(group/'vendor/location')[1]+'\n'+select(group/'vendor/apple/devices')[1]+'\n'+'\n'.join((folder/name).read_text() for name in (group/'join.list').read_text().splitlines())

def main():
    if not os.environ.get('KMUTATE_ROOT'):
        sweep=json.loads((oracle/'runner-sweep.json').read_text())
        if sweep['compiler']!=report['compiler'] or sweep['exact3']!=report['exact3']:
            raise RuntimeError('runner sweep needs the current compiler and Exact3 pins')
        for path,digest in sweep['sha256'].items():
            if hashlib.sha256(Path(path).read_bytes()).hexdigest()!=digest:
                raise RuntimeError('stale runner sweep for '+path)
    body=source()
    guard=terminal.replay(oracle)
    watch_tests=watch.replay(oracle)
    routes=route.replay(oracle)
    responses=response.replay(oracle)
    http=http_cases.replay(oracle)
    assets=asset_cases.replay(oracle)
    lifecycle=live.replay(oracle)
    command_tests=command.replay(oracle)
    sim_tests=sim.replay(oracle)
    runners=runner.replay(oracle)
    tests=runners+sim_tests+command_tests+guard+watch_tests+routes+responses+http+assets+lifecycle
    print(w,flush=True)
    if mode!='sample':
        run.build(body)
        report['tests']=run.replay(body,tests)
        print(report['lean'],report['tests']['passed'],flush=True)
    names=re.findall(r'^pub fn (test_xcli_\w+)\(\)',tests,re.M)
    wasm=tests.replace('pub fn test_xcli_', '@export_abi\npub fn test_xcli_')
    (w/'manual.lsrk').write_text(body+'\n'+wasm+'\n')
    args=[a for name in re.findall(r'@export_abi\npub fn (\w+)',body+wasm) for a in ('--wasm-export','laser_'+name)]
    build=json.loads(run.run(run.laser,'build','manual.lsrk','--target=wasm32','--lean','--release',*args,'--json'))
    assert build['ok'] and build['verification_mode']=='lean4'
    calls=int(run.run('node',oracle/'wasm.mjs',len(names)))
    report['wasm32']=dict(calls=calls,approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'])
    print(report['wasm32'],flush=True)
    if mode in ('all','bench'):
        report['rustc']=run.run('rustc','--version').strip()
        report['terminal']=terminal.compare(run,w,oracle)
        report['watch']=watch.compare(run,w,oracle)
        report['routes']=route.compare(run,w,oracle)
        report['response']=response.compare(run,w,oracle)
        report['http']=http_cases.compare(run,w,oracle)
        report['serve']=asset_cases.compare(run,w,oracle)
        report['lifecycle']=live.compare(run,w,oracle)
        report['command']=command.compare(run,w,oracle)
        report['sim']=sim.compare(run,w,oracle)
        report['runners']=runner.compare(run,w,oracle)
        report['device_provider']=devices.compare(run,w,oracle)
        print('Transcripts',report['terminal'],flush=True)
    if mode=='bench':
        import cost
        cost.measure(w,oracle,report,'terminal_cases',10000)
        cost.measure(w,oracle,report,'watch_cases',150)
        cost.measure(w,oracle,report,'route_cases',10000)
        cost.measure(w,oracle,report,'response_cases',2000)
        cost.measure(w,oracle,report,'http_cases',20000)
        cost.measure(w,oracle,report,'asset_cases',2000)
        cost.measure(w,oracle,report,'live_cases',500)
        cost.measure(w,oracle,report,'command_cases',1000)
        cost.measure(w,oracle,report,'sim_cases',10000)
        cost.measure(w,oracle,report,'runner_cases',1000)
    if mode=='all':
        report["mutations"]=runner.mutations(run,batch,body,runners)+sim.mutations(run,batch,body,sim_tests)+command.mutations(run,batch,body,command_tests)+terminal.mutations(run,batch,body,guard)+watch.mutations(run,batch,body,watch_tests)+route.mutations(run,batch,body,routes)+response.mutations(run,batch,body,responses)+http_cases.mutations(run,batch,body,http)+asset_cases.mutations(run,batch,body,assets)+live.mutations(run,batch,body,lifecycle)
        (group/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    shutil.rmtree(w)

if __name__=='__main__': main()
