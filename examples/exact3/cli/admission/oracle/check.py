import json,os,shutil,sys
from pathlib import Path
sys.path[:0]=[str(Path('oracle').resolve()),str(Path('admission/oracle').resolve()),str(Path('fix/oracle').resolve())]
import run,join,reference,vectors_fmt

mode=sys.argv[1] if len(sys.argv)>1 else 'all'
assert mode in ('all','k','bench','sample')
w,report=run.work,run.report
oracle=Path('admission/oracle').resolve()
print(w,flush=True)
join.stitch(w,[r for r in join.groups() if r['group'] in ('manual','parse','admission','catalog','fix')])
body=(w/'joined.lsrk').read_text()
if mode!='sample':
    run.build(body)
    tests=vectors_fmt.replay(oracle)
    report['tests']=run.replay(body,tests)
    print(report['lean'],report['tests'],flush=True)
if mode!='bench':
    vectors_fmt.wasm(oracle,w)
    (w/'manual.lsrk').write_text(body)
    data=json.loads(run.run(run.laser,'build','manual.lsrk','--release','--lean',
        '--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=2097152',
        '--wasm-export','laser_xcli_fmt','--wasm-export','laser_xcli_fmt_write','--json'))
    assert data['ok'] and data['verification_mode']=='lean4'
    report['wasm32']=dict(approved=data['lean_approved'],residual=data['lean_total']-data['lean_approved'],
        calls=int(run.run('node',oracle/'wasm.mjs')))
    print(report['wasm32'],flush=True)
if mode in ('all','bench'):
    os.environ['XCLI_BINDINGS']=str(w/'abi/manual.rs')
    report['rustc']=run.run('rustc','--version').strip()
    reference.compare(run,oracle,w)
if mode=='bench':
    from timing import measure
    measure(w,oracle,report)
if mode=='all':
    from faults_fmt import mutations
    report['mutations']=mutations(run,body,tests)
    (oracle.parent/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
shutil.rmtree(w)
