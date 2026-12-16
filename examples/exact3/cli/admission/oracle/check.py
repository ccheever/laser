import json,os,shutil,sys
from pathlib import Path
sys.path[:0]=[str(Path('oracle').resolve()),str(Path('admission/oracle').resolve()),str(Path('fix/oracle').resolve())]
import collect,seams
import run,join,guidance,site_map,reference,vectors_fmt,streams,vectors_stream,sites,vectors_site,modules,vectors_module,reports,vectors_report,locations,vectors_path,contexts,vectors_context

version=run.run(run.laser,'--version').strip()
assert 'git='+run.report['compiler'] in version, version
run.report['laser_version']=version
mode=sys.argv[1] if len(sys.argv)>1 else 'all'
if mode=='integration':
    from integrated import suites
    suites(run,join,Path('admission/oracle').resolve())
    shutil.rmtree(run.work)
    sys.exit(0)
assert mode in ('all','k','bench','sample','seams','transfer-native','transfer-sample')
w,report=run.work,run.report
oracle=Path('admission/oracle').resolve()
print(w,flush=True)
join.stitch(w,[r for r in join.groups() if r['group'] in ('manual','parse','admission','catalog','fix')])
body=(w/'joined.lsrk').read_text()
if mode in ('transfer-native','transfer-sample'):
    import transfer_native
    body=transfer_native.select(body,oracle.parent)
    if mode=='transfer-native':
        run.build(body)
        print('Lean',report['lean'],flush=True)
        transfer_native.exercise(run,oracle,w)
        (oracle.parent/'transfer-native.json').write_text(json.dumps(report,indent=2)+'\n')
        shutil.rmtree(w)
        sys.exit(0)
    mode='sample'
if mode in ('all','bench','seams'):
    assert collect.harvest(run.tree,w)==collect.table.read_bytes()
    report['collector_events']=len(collect.table.read_text().splitlines())
if mode!='sample':
    run.build(body)
    if mode in ('all','seams','bench'):
        os.environ['XCLI_BINDINGS']=str(w/'abi/manual.rs')
        report['rustc']=run.run('rustc','--version').strip()
        report['generated_seams']=seams.exercise(run.run,run.tree,oracle,w)
        print('Generated admission cases',report['generated_seams'],flush=True)
        if mode=='seams' or sys.argv[1:]==['bench','sites']:
            seams.projected_maps(run,oracle,w)
            if mode=='bench':
                from timing import measure
                measure(w,oracle,report,tasks=('small',),output='projected-timing.json')
            (oracle.parent/'seams-comparison.json').write_text(json.dumps(report,indent=2)+'\n')
            shutil.rmtree(w)
            sys.exit(0)
    tests='\n'.join(p.read_text() for p in sorted(oracle.glob('*_transfer_edges.lsrk')))+'\n'+(oracle/'capacity_edges.lsrk').read_text()+'\n'+vectors_fmt.replay(oracle)+guidance.replay(oracle)+(oracle/'site_map_vectors.lsrk').read_text()
    stream_tests=vectors_stream.replay(oracle)
    site_tests=vectors_site.replay(oracle)
    module_tests=vectors_module.replay(oracle)
    report_tests=vectors_report.replay(oracle)
    path_tests=vectors_path.replay(oracle)
    context_tests=vectors_context.replay(oracle)
    report['tests']=run.replay(body,collect.replay()+'\n'+(oracle/'session_vectors.lsrk').read_text()+'\n'+context_tests+vectors_context.edges(oracle)+tests+stream_tests+site_tests+module_tests+report_tests+path_tests)
    print(report['lean'],report['tests']['passed'],flush=True)
if mode!='bench':
    (w/'guidance.json').write_text(json.dumps(guidance.source(oracle)))
    vectors_fmt.wasm(oracle,w)
    vectors_stream.wasm(oracle,w)
    vectors_site.wasm(oracle,w)
    vectors_module.wasm(oracle,w)
    vectors_report.wasm(oracle,w)
    vectors_path.wasm(oracle,w)
    vectors_context.wasm(oracle,w)
    (w/'manual.lsrk').write_text(body+'\n'+(oracle/'style_edges.lsrk').read_text()+'\n'+(oracle/'context_edges.lsrk').read_text())
    data=json.loads(run.run(run.laser,'build','manual.lsrk','--release','--lean',
        '--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=2097152',
        '--wasm-export','laser_xcli_fmt','--wasm-export','laser_xcli_fmt_write',
        '--wasm-export','laser_xcli_check_read','--wasm-export','laser_xcli_check',
        '--wasm-export','laser_xcli_check_id','--wasm-export','laser_xcli_check_buffers',
        '--wasm-export','laser_xcli_check_overlay','--wasm-export','laser_cli_overlay_put',
        '--wasm-export','laser_xcli_session_buffer','--wasm-export','laser_cli_cx_key_step',
        '--wasm-export','laser_xcli_session_call','--wasm-export','laser_xcli_session_done',
        '--wasm-export','laser_xcli_admission_capacity',
        '--wasm-export','laser_xcli_platform_guidance','--wasm-export','laser_xcli_site_new','--wasm-export','laser_xcli_site_add',
        '--wasm-export','laser_xcli_site_ids','--wasm-export','laser_xcli_admit','--wasm-export','laser_xcli_admit_guidance',
        '--wasm-export','laser_xcli_admit_style','--wasm-export','laser_xcli_admit_duplicate',
        '--wasm-export','laser_xcli_admit_finding',
        '--wasm-export','laser_xcli_module','--wasm-export','laser_xcli_module_failure',
        '--wasm-export','laser_xcli_module_files','--wasm-export','laser_xcli_module_manifest',
        '--wasm-export','laser_xcli_module_created','--wasm-export','laser_xcli_module_inspect',
        '--wasm-export','laser_xcli_admission_step','--wasm-export','laser_xcli_module_receipt',
        '--wasm-export','laser_xcli_check_issue','--wasm-export','laser_xcli_check_platform',
        '--wasm-export','laser_xcli_check_target','--wasm-export','laser_xcli_check_report',
        '--wasm-export','laser_xcli_admit_display','--wasm-export','laser_xcli_admit_lookup',
        '--wasm-export','laser_xcli_admit_requests','--wasm-export','laser_xcli_admit_ranges',
        '--wasm-export','laser_xcli_admit_next','--wasm-export','laser_xcli_admit_locale',
        '--wasm-export','laser_xcli_admit_previous','--wasm-export','laser_xcli_style_edges','--wasm-export','laser_xcli_context_edges',
        '--wasm-export','laser_xcli_admit_span','--json'))
    assert data['ok'] and data['verification_mode']=='lean4'
    report['wasm32']=dict(approved=data['lean_approved'],residual=data['lean_total']-data['lean_approved'],
        calls=int(run.run('node',oracle/'wasm.mjs')))
    print(report['wasm32'],flush=True)
    if mode=='sample':
        from growth import verify
        report['growth_mutations']=verify(oracle.parent,report)
        small='\n'.join((oracle.parent/file).read_text() for file in ('site_map.lsrk','capacity.lsrk'))
        edges='\n'.join((oracle/file).read_text() for file in ('capacity_edges.lsrk','site_map_vectors.lsrk'))
        report['tests']=run.replay(small,edges+'\n'+collect.replay())
        report['scope']='Full Wasm vectors and focused site map, event and capacity replay'
        (oracle.parent/('transfer-sample.json' if sys.argv[1:]==['transfer-sample'] else 'sample-comparison.json')).write_text(json.dumps(report,indent=2)+'\n')
if mode in ('all','bench'):
    os.environ['XCLI_BINDINGS']=str(w/'abi/manual.rs')
    report['rustc']=run.run('rustc','--version').strip()
    streams.compare(run,oracle,w)
    streams.generated(run,oracle,w)
    streams.overlay_controls(run,oracle,w)
    sites.compare(run,oracle,w)
    guidance.compare(run,oracle,w)
    if mode=='all': guidance.controls(run,oracle,w)
    site_map.compare(run,oracle,w)
    if mode=="all": site_map.controls(run,oracle,w)
    contexts.compare(run,oracle,w)
    reports.compare(run,oracle,w)
    reports.generated(run,w)
    locations.compare(run,oracle,w)
    modules.compare(run,oracle,w)
    modules.generated(run,oracle,w)
    reference.compare(run,oracle,w)
if mode=='bench':
    import context_timing
    context_timing.measure(w,oracle,report)
    from timing import measure
    measure(w,oracle,report)
    measure(w,oracle,report,tasks=('preview','native'),output='guidance-timing.json')
    measure(w,oracle,report,tasks=('small','spread','repeat'),output='site_map-timing.json')
    measure(w,oracle,report,tasks=('create','inspect'),output='module-timing.json')
    measure(w,oracle,report,tasks=('one','many'),output='report-timing.json')
    measure(w,oracle,report,tasks=('paths','lookup'),output='path-timing.json')
if mode=='all':
    from growth import verify
    report['growth_mutations']=verify(oracle.parent,report)
    from faults_fmt import mutations
    import faults_context,faults_stream,faults_site,faults_module,faults_report,faults_path
    report['mutations']=mutations(run,body,tests)+faults_stream.mutations(run,body,stream_tests)+faults_site.mutations(run,body,site_tests)+faults_module.mutations(run,body,module_tests)+faults_report.mutations(run,body,report_tests)+faults_path.mutations(run,body,path_tests)
    report['mutations']+=faults_context.mutations(run,body,context_tests,oracle)
    (oracle.parent/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
shutil.rmtree(w)
