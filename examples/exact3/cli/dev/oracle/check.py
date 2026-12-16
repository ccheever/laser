"""Exercise development controllers with simulated host operations."""
from pathlib import Path
import json,os,re,shutil,sys
sys.path[:0]=['dev/oracle','oracle','fix/oracle']
import run, batch, terminal, watch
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
    folder=Path(os.environ.get('KMUTATE_ROOT','.'))/'dev'
    return header+select(group/'vendor/contract_surface')[1]+'\n'+'\n'.join((folder/name).read_text() for name in (group/'join.list').read_text().splitlines())

def main():
    body=source()
    guard=terminal.replay(oracle)
    watch_tests=watch.replay(oracle)
    tests=guard+watch_tests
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
        print('Transcripts',report['terminal'],flush=True)
    if mode=='bench':
        import cost
        cost.measure(w,oracle,report,'terminal_cases',10000)
        cost.measure(w,oracle,report,'watch_cases',150)
    if mode=='all':
        report['mutations']=terminal.mutations(run,batch,body,guard)+watch.mutations(run,batch,body,watch_tests)
        (group/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    shutil.rmtree(w)

if __name__=='__main__': main()
