"""Check the ordered projections against the untouched private Rust model."""
import json,os,shutil,sys
from pathlib import Path
sys.path.insert(0,str(Path('oracle').resolve()))
import join,run,normalize,controller,projection,written,reason,outcome,item,asked,file_name,vectors,replacement,decision,order,inputs,decoder

mode=sys.argv[1] if len(sys.argv)>1 else 'all'
assert mode in ('all','k','sample','bench')
w,report=run.work,run.report
oracle=Path('fix/oracle').resolve()
print(w,flush=True)
join.stitch(w,[r for r in join.groups() if r['group'] in ('manual','parse','catalog','fix')])
body=(w/'joined.lsrk').read_text()
if mode in ('all','bench'):
    report['rustc']=run.run('rustc','--version').strip()
    source=run.tree/'cli/src/ops/fix'
    shutil.copy(source/'model.rs',w)
    shutil.copy(oracle/'adapter/loan.rs',w)
    shutil.copy(oracle/'harvest.rs',w)
    # The two private functions and deterministic generator are unchanged.
    (w/'cases.rs').write_bytes((source/'model_tests.rs').read_bytes()+b'\n'+(oracle/'cases.rs').read_bytes())
    run.link(w/'harvest.rs','harvest')
    report['generated']=int(run.run(w/'harvest'))
    (w/'answers.bin').rename(w/'stock.bin')
    assert (w/'rows.bin').read_bytes()==(oracle/'rows.bin').read_bytes()
if mode!='sample':
    run.build(body)
    tests=vectors.replay(oracle)
    traces=replacement.traces(oracle)
    decisions=decision.replay(oracle)
    schedules=order.replay(oracle)
    reading=inputs.replay(oracle)
    decoded=decoder.replay(oracle)
    report['tests']=run.replay(body,controller.replay(oracle)+projection.replay(oracle)+written.replay(oracle)+reason.replay(oracle)+outcome.replay(oracle)+item.replay(oracle)+asked.replay(oracle)+file_name.replay(oracle)+tests+traces+decisions+schedules+reading+decoded+normalize.replay(oracle))
    print(report['lean'],report['tests'],flush=True)
if mode!='bench':
    normalize.wasm(oracle,w)
    decoder.wasm(oracle,w)
    (w/'controller.json').write_text(json.dumps(controller.vectors(oracle)))
    (w/'projection.json').write_text(json.dumps([list(map(list,row)) for row in projection.data(oracle)]))
    (w/'written.json').write_text(json.dumps(list(written.data(oracle))))
    (w/'reason.json').write_text(json.dumps(list(reason.data(oracle))))
    (w/'outcome.json').write_text(json.dumps(list(outcome.data(oracle))))
    (w/'item.json').write_text(json.dumps(list(item.data(oracle))))
    (w/'asked.json').write_text(json.dumps(list(asked.data(oracle))))
    (w/'manual.lsrk').write_text(body+'\n'+(oracle/'probes.lsrk').read_text())
    info=json.loads(run.run(run.laser,'build','manual.lsrk','--release','--lean',
                         '--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=2097152','--wasm-export','laser_xcli_fix_rows','--wasm-export','laser_xcli_fix_class','--wasm-export','laser_xcli_fix_probe','--wasm-export','laser_xcli_fix_replace','--wasm-export','laser_xcli_fix_file','--wasm-export','laser_xcli_fix_io',
                         '--wasm-export','laser_xcli_fix_normalize','--wasm-export','laser_xcli_fix_selection','--wasm-export','laser_xcli_fix_decisions','--wasm-export','laser_xcli_fix_request',
                         '--wasm-export','laser_xcli_fix_value','--wasm-export','laser_xcli_fix_counts','--wasm-export','laser_xcli_fix_row',
                         '--wasm-export','laser_xcli_written_store','--wasm-export','laser_xcli_written_size',
                         '--wasm-export','laser_xcli_reason_store',
                         '--wasm-export','laser_xcli_outcome_open','--wasm-export','laser_xcli_outcome_get','--wasm-export','laser_xcli_outcome_save',
                         '--wasm-export','laser_xcli_item_index','--wasm-export','laser_xcli_item_get','--wasm-export','laser_xcli_item_append','--wasm-export','laser_xcli_item_commit',
                         '--wasm-export','laser_xcli_asked_open','--wasm-export','laser_xcli_asked_get','--wasm-export','laser_xcli_asked_bind',
                         '--wasm-export','laser_xcli_fix_name_store','--wasm-export','laser_xcli_fix_name_load',
                         '--wasm-export','laser_xcli_fix_emit','--wasm-export','laser_xcli_fix_identity','--wasm-export','laser_xcli_fix_schedule','--wasm-export','laser_xcli_fix_groups',
                         '--wasm-export','laser_xcli_fix_records','--wasm-export','laser_xcli_fix_read','--wasm-export','laser_xcli_fix_malformed','--wasm-export','laser_xcli_fix_decode','--json'))
    assert info['ok'] and info['verification_mode']=='lean4'
    report['wasm32']=dict(approved=info['lean_approved'],residual=info['lean_total']-info['lean_approved'],
                          calls=int(run.run('node',oracle/'wasm.mjs')))
    print(report['wasm32'],flush=True)
if mode in ('all','bench'):
    os.environ['XCLI_BINDINGS']=str(w/'abi/manual.rs')
    run.link(w/'harvest.rs','bridge','--cfg','bridge','-L','.','-lstatic=manual')
    report['compared']=int(run.run(w/'bridge'))
    assert report['generated']==report['compared']==4007
    from integration import install_model
    from filecmp import cmp
    assert cmp(w/'stock.bin',w/'answers.bin',shallow=False)
    dest=w/'typed_model'
    dest.mkdir()
    shutil.copy(w/'model.rs',dest)
    install_model(oracle/'adapter',dest/'model.rs')
    parse=Path('parse/oracle/adapter/parse.rs').read_text()
    (w/'parse.rs').write_text(parse[parse.index('pub(crate) struct Reader'):parse.index('    fn fix(')]+'}\n')
    run.link(w/'harvest.rs','typed','--cfg','typed','-L','.','-lstatic=manual')
    report['adapter_lists']=int(run.run(w/'typed'))
    assert report['adapter_lists']==report['compared']
    assert cmp(w/'stock.bin',w/'answers.bin',shallow=False)
    print('Compared',report['compared'],'including the adapter',flush=True)
    replacement.check_files(run,oracle,w,source)
    decision.check_files(run,oracle,w,source)
    order.check_files(run,oracle,w,source)
    if mode=="all":
        file_name.controls(run,oracle,w)
        asked.controls(run,oracle,w)
        item.controls(run,oracle,w)
        outcome.controls(run,oracle,w)
        reason.controls(run,oracle,w)
        written.controls(run,oracle,w)
    inputs.compare(run,oracle,w)
    decoder.compare(run,oracle,w)
    normalize.compare(run,oracle,w)
if mode=='bench':
    from timing import measure
    measure(w,oracle,report)
if mode=='all':
    from faults import mutations
    report['mutations']=mutations(run,body,tests)+replacement.mutations(run,body,traces)+decision.mutations(run,body,decisions)+order.mutations(run,body,schedules)+inputs.mutations(run,body,reading)+decoder.mutations(run,body,decoded)+normalize.mutations(run,body,normalize.replay(oracle))
    (oracle.parent/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
shutil.rmtree(w)
