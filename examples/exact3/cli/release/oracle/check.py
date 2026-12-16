import json,os,shutil,sys
from pathlib import Path
sys.path[:0]=['oracle','release/oracle','fix/oracle']
import run,join,stderr_cases,vectors_stderr,android,vectors_android,signing,vectors_sign,steps,vectors_step,verify,vectors_verify,updates,vectors_update,why,vectors_why,setups,vectors_setup,builds,vectors_build,host_packs,vectors_host,pushes,vectors_push,vectors_receipt,symbols,vectors_symbols,migrations,vectors_migrate

mode=sys.argv[1] if len(sys.argv)>1 else 'all'
assert mode in ('all','k','bench','sample')
w,report=run.work,run.report
oracle=Path('release/oracle').resolve()
print(w,flush=True)
from stage import stage
import ios, mac, success, transfers, transfer_sweep
body=stage(w,admission=True)
assert (oracle.parent/'vendor/client/update.lsrk').read_bytes()==Path('../toolchain/client/update.lsrk').read_bytes()
snapshot=max(p for p in Path('../base/snapshot').iterdir() if p.name.isdigit())
report['base']={}
toml=Path('catalog/vendor/toml')
assert Path('catalog/vendor/base/dg_reader.lsrk').read_bytes()==b'\n'.join(
    (toml/(part+'.lsrk')).read_bytes() for part in ('reader','position','diagnostic'))
for path in [*sorted(Path('vendor/base').glob('*.lsrk')),Path('catalog/vendor/base/digest.lsrk'),
             *sorted(toml.glob('*.lsrk'))]:
    name=Path('toml')/path.name if path.parent==toml else Path(path.name)
    actual=snapshot/name
    if name==Path('toml/diagnostic.lsrk') and not actual.exists():
        actual=Path('../base')/name
    assert path.read_bytes()==actual.read_bytes(),path
    report['base'][str(path)]=str(actual)
assert Path('admission/vendor/session/shared.lsrk').read_bytes()==Path('../contract/cli/shared.lsrk').read_bytes()
print('Base snapshot',snapshot.name,flush=True)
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
    report['tests']=run.replay(body,transfers.vectors(oracle)+success.replay(oracle)+mac.replay(oracle)+ios.replay(oracle)+tests+vectors_stderr.replay(oracle)+vectors_android.replay(oracle)+vectors_sign.replay()+vectors_step.replay(oracle)+update_tests+why_tests+setup_tests+build_tests+host_tests+receipt_tests+push_tests+symbol_tests+migration_tests)
    print(report['lean'], report['tests']['passed'],flush=True)
if mode!='bench':
    shutil.copy(oracle/'ios.jsonl',w)
    shutil.copy(oracle/'mac.jsonl',w)
    shutil.copy(oracle/'success.jsonl',w)
    vectors_verify.wasm(oracle,w)
    import catalog_comparison, record_comparison
    record_comparison.wasm(oracle,w)
    catalog_comparison.wasm(oracle,w)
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
        '--wasm-export','laser_xcli_record_append','--wasm-export','laser_xcli_lookup','--wasm-export','laser_xcli_receipt_field',
        '--wasm-export','laser_xcli_catalog_append','--wasm-export','laser_xcli_session_next','--wasm-export','laser_xcli_session_step',
        '--wasm-export','laser_xcli_archive_advance','--wasm-export','laser_xcli_archive_site',
        '--wasm-export','laser_xcli_update_success','--wasm-export','laser_xcli_macos','--wasm-export','laser_xcli_ios_build','--wasm-export','laser_xcli_replay','--wasm-export','laser_xcli_verify',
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
        '--wasm-export','laser_xcli_provider_commit','--wasm-export','laser_xcli_migration_open','--wasm-export','laser_xcli_files_begin','--wasm-export','laser_xcli_files_push',
        '--wasm-export','laser_xcli_files_select','--wasm-export','laser_xcli_symbols','--wasm-export','laser_xcli_migrate','--json'))
    assert data['ok'] and data['verification_mode']=='lean4'
    report['wasm32']=dict(approved=data['lean_approved'],residual=data['lean_total']-data['lean_approved'],
        calls=int(run.run('node',oracle/'wasm.mjs')))
    print(report['wasm32'],flush=True)
if mode in ('all','bench'):
    os.environ['XCLI_BINDINGS']=str(w/'abi/manual.rs')
    report['rustc']=run.run('rustc','--version').strip()
    if mode == 'all':
        import entry_controls
        entry_controls.enable(run,oracle,w)
    verify.compare(run,oracle,w)
    if mode=='all':
        ios.compare(run,oracle,w)
        mac.compare(run,oracle,w)
        import presentations
        presentations.compare(run,oracle,w)
        success.compare(run,oracle,w)
        import vectors_catalog_writer
        vectors_catalog_writer.compare(run,oracle,w)
        catalog_comparison.generated(run,oracle,w)
    verify.generated(run,oracle,w)
    updates.compare(run,oracle,w)
    if mode == 'all':
        import adapter_controls
        adapter_controls.check(run, oracle, w)
    updates.live(run,oracle,w)
    why.compare(run,oracle,w)
    why.generated(run,oracle,w)
    if mode == 'all': record_comparison.compare(run,oracle,w)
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
    import targeted, suites, sweep, mac_sweep, success_sweep, csv
    entry_controls.finish(run,oracle)
    report['integration']=suites.compare(run.tree,w,oracle)
    for name, module in [('ios', sweep), ('macos',mac_sweep), ('success',success_sweep)]:
        cached=module.sweep()
        with (oracle.parent/(name+'-mutations.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        with (oracle.parent/'mutation-survivors.tsv').open() as f:
            reasons=list(csv.DictReader(f,delimiter='\t'))
        signature=lambda row:tuple(row[k] for k in ('file','line','was','became'))
        survivors=[signature(row) for row in rows if row['result']=='SURVIVED']
        assert rows and all(row['result'] in ('refused','SURVIVED') for row in rows)
        assert survivors==[signature(row) for row in reasons if row['file']==name+'.lsrk' and row['reason']]
        report[name+'_mutations']=dict(**cached, refused=len(rows)-len(survivors), equivalent=survivors)
    for name in transfers.EXTRA:
        report[name+'_mutations']=transfer_sweep.sweep(name)
    report['mutations']=targeted.check(run, body, dict(ios=ios.replay(oracle),
        verify=tests, update=update_tests, why=why_tests, setup=setup_tests, push=push_tests,
        symbols=symbol_tests, migrate=migration_tests))
    report['tests'].pop('entries')
    report['rungs']={'1':'lean and wasm32','2':'tests, Rust comparisons and mutations',
                     '3':'integration compared by name, stock failures remain'}
    (oracle.parent/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
shutil.rmtree(w)
