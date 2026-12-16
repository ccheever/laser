import json,os,shutil,sys
from pathlib import Path
sys.path[:0]=['oracle','release/oracle','fix/oracle']
import run,join,stderr_cases,vectors_stderr,android,vectors_android,signing,vectors_sign,steps,vectors_step,verify,vectors_verify,updates,vectors_update,why,vectors_why,setups,vectors_setup,builds,vectors_build,host_packs,vectors_host,pushes,vectors_push,vectors_receipt,symbols,vectors_symbols,migrations,vectors_migrate

mode=sys.argv[1] if len(sys.argv)>1 else 'all'
assert mode in ('all','k','bench','sample')
w,report=run.work,run.report
oracle=Path('release/oracle').resolve()
print(w,flush=True)
join.stitch(w,[r for r in join.groups() if r['group'] in ('manual','parse','release','catalog','fix')])
body=(w/'joined.lsrk').read_text()
if mode!='sample':
    run.build(body)
    tests=vectors_verify.replay(oracle)
    update_tests=vectors_update.replay(oracle)
    why_tests=vectors_why.replay(oracle)
    host_tests=vectors_host.replay(oracle)
    build_tests=vectors_build.replay(oracle)
    setup_tests=vectors_setup.replay(oracle)
    migration_tests=vectors_migrate.replay(oracle)
    symbol_tests=vectors_symbols.replay(oracle)
    push_tests=vectors_push.replay(oracle)
    receipt_tests=vectors_receipt.replay(oracle)
    report['tests']=run.replay(body,tests+vectors_stderr.replay(oracle)+vectors_android.replay(oracle)+vectors_sign.replay()+vectors_step.replay(oracle)+update_tests+why_tests+setup_tests+build_tests+host_tests+receipt_tests+push_tests+symbol_tests+migration_tests)
    print(report['lean'],report['tests'],flush=True)
if mode!='bench':
    vectors_verify.wasm(oracle,w)
    vectors_update.wasm(oracle,w)
    vectors_why.wasm(oracle,w)
    vectors_setup.wasm(oracle,w)
    vectors_build.wasm(oracle,w)
    vectors_host.wasm(oracle,w)
    vectors_step.wasm(oracle,w)
    vectors_sign.wasm(w)
    vectors_stderr.wasm(oracle,w)
    vectors_android.wasm(oracle,w)
    vectors_migrate.wasm(oracle,w)
    vectors_symbols.wasm(oracle,w)
    vectors_push.wasm(oracle,w)
    vectors_receipt.wasm(oracle,w)
    (w/'manual.lsrk').write_text(body)
    data=json.loads(run.run(run.laser,'build','manual.lsrk','--release','--lean',
        '--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=2097152',
        '--wasm-export','laser_xcli_replay','--wasm-export','laser_xcli_verify',
        '--wasm-export','laser_xcli_wait','--wasm-export','laser_xcli_update',
        '--wasm-export','laser_xcli_android_stderr',
        '--wasm-export','laser_xcli_android_begin','--wasm-export','laser_xcli_android_packet',
        '--wasm-export','laser_xcli_android_reply','--wasm-export','laser_xcli_sign_choice','--wasm-export','laser_xcli_sign_action',
        '--wasm-export','laser_xcli_step_line','--wasm-export','laser_xcli_step_finish',
        '--wasm-export','laser_xcli_revision','--wasm-export','laser_xcli_why',
        '--wasm-export','laser_xcli_why_result','--wasm-export','laser_xcli_setup',
        '--wasm-export','laser_xcli_host_pack','--wasm-export','laser_xcli_build','--wasm-export','laser_xcli_web_measure',
        '--wasm-export','laser_xcli_build_sdk','--wasm-export','laser_xcli_setup_probe','--wasm-export','laser_xcli_signing_unavailable',
        '--wasm-export','laser_xcli_push_receipt','--wasm-export','laser_xcli_push_pair',
        '--wasm-export','laser_xcli_push','--wasm-export','laser_xcli_symbolicate',
        '--wasm-export','laser_xcli_files_begin','--wasm-export','laser_xcli_files_push',
        '--wasm-export','laser_xcli_files_select','--wasm-export','laser_xcli_symbols','--wasm-export','laser_xcli_migrate','--json'))
    assert data['ok'] and data['verification_mode']=='lean4'
    report['wasm32']=dict(approved=data['lean_approved'],residual=data['lean_total']-data['lean_approved'],
        calls=int(run.run('node',oracle/'wasm.mjs')))
    print(report['wasm32'],flush=True)
if mode in ('all','bench'):
    os.environ['XCLI_BINDINGS']=str(w/'abi/manual.rs')
    report['rustc']=run.run('rustc','--version').strip()
    verify.compare(run,oracle,w)
    verify.generated(run,oracle,w)
    updates.compare(run,oracle,w)
    updates.live(run,oracle,w)
    why.compare(run,oracle,w)
    why.generated(run,oracle,w)
    setups.compare(run,oracle,w)
    builds.compare(run,oracle,w)
    builds.probes(run,oracle,w)
    stderr_cases.compare(run,oracle,w)
    if mode=="all": stderr_cases.controls(run,oracle,w)
    android.compare(run,oracle,w)
    if mode=="all": android.controls(run,oracle,w)
    signing.compare(run,oracle,w)
    if mode=="all": signing.controls(run,oracle,w)
    steps.compare(run,oracle,w)
    if mode=="all": steps.controls(run,oracle,w)
    host_packs.compare(run,oracle,w)
    if mode=="all": host_packs.controls(run,oracle,w)
    pushes.compare(run,oracle,w)
    if mode=="all": pushes.controls(run,oracle,w)
    symbols.compare(run,oracle,w)
    migrations.compare(run,oracle,w)
    if mode=="all": migrations.controls(run,oracle,w)
if mode=='bench':
    from timing import measure
    measure(w,oracle,report)
    measure(w,oracle,report,('webplan','build'),'build-timing.json')
    measure(w,oracle,report,('stderr',),'stderr-timing.json')
    measure(w,oracle,report,('android',),'android-timing.json')
    measure(w,oracle,report,('sign',),'sign-timing.json')
    measure(w,oracle,report,('step',),'step-timing.json')
    measure(w,oracle,report,('host',),'host-timing.json')
    measure(w,oracle,report,('flags','provider'),'update-timing.json')
    measure(w,oracle,report,('revision','route','answer'),'why-timing.json')
    measure(w,oracle,report,('signing','setup'),'setup-timing.json')
    measure(w,oracle,report,('inventory','walk'),'files-timing.json')
    measure(w,oracle,report,('resolve','symbolicate'),'symbols-timing.json')
    measure(w,oracle,report,('profile','receipts'),'push-timing.json')
if mode=='all':
    from faults_verify import mutations
    import faults_update,faults_why,faults_setup,faults_push,faults_symbols,faults_migrate
    report['mutations']=mutations(run,body,tests)+faults_update.mutations(run,body,update_tests)+faults_why.mutations(run,body,why_tests)+faults_setup.mutations(run,body,setup_tests)+faults_push.mutations(run,body,push_tests)+faults_symbols.mutations(run,body,symbol_tests)+faults_migrate.mutations(run,body,migration_tests)
    (oracle.parent/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
shutil.rmtree(w)
