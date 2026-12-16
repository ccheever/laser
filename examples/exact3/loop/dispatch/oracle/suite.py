from pathlib import Path
import json,subprocess,shutil,os,re
import check as c
import record,generated,steer_audit
import mutate,guards,sweep,runtime,runtime_sweep,owner_guards,project

def vendors():
    snapshot=max(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))
    for path in Path('vendor/base').glob('*.lsrk'):
        assert path.read_bytes()==(snapshot/path.name).read_bytes(),path
    print('Base matches',snapshot.name,flush=True)
    return snapshot.name

def differential(source):
    checks=c.exercise(source)
    n=len(c.vectors.read_text().splitlines())
    (c.work/'guards.js').write_text(Path('oracle/wasm.js').read_text()+'\n'+Path('oracle/guards.js').read_text())
    assert int(c.run(['node','guards.js','dispatch.wasm',c.vectors]))==n
    checks.update(command='laser test cases.lsrk --json',vectors=n,wasm_calls=n,
                  wasm_command='node guards.js dispatch.wasm oracle/vectors.jsonl')
    cmd=['build','digest.lsrk','--lean','--release','--json','--emit-abi','abi','--static-lib','libdigest.a']
    b=json.loads(c.run([c.laser]+cmd))
    assert b['ok'] and b['verification_mode']=='lean4'
    checks['digest']=dict(command='laser '+' '.join(cmd),approved=b['lean_approved'],
                          residual=b['lean_total']-b['lean_approved'])
    checks["records"]=record.verify()
    if c.mode=="check":
        checks["generated"]=generated.run(Path(os.environ["RUST_TREE"]),c.work,1000000)
    return checks

def owner():
    old=c.work
    try:
        c.work=old/'runtime'
        source=runtime.stage()
        builds=c.build()
        checks=runtime.test(source)
        assert checks['failed']==0 and checks['passed']==sum(x.count('pub fn test_') for x in runtime.walks())
        owner_guards.write_tests()
        c.run(['node','owner.js','dispatch.wasm'])
        return dict(builds=builds,checks=checks,command='laser test owner.lsrk --json',wasm='node owner.js dispatch.wasm')
    finally:
        c.work=old

def mutations():
    assert Path('order').read_text().splitlines()==c.order+runtime.parts+[project.name,'record.lsrk','selection.lsrk','allowance.lsrk']
    data=dict(projection=project.verify(),core=sweep.verify(),owner=runtime_sweep.verify(),named=mutate.verify(),
              followups=guards.verify(),owner_followups=owner_guards.verify())
    data['commands']=['python3 -B oracle/'+name+'.py' for name in
                      ['sweep','guards','mutate','runtime_sweep','owner_guards']]
    data['commands'].append('python3 -B oracle/project.py audit')
    for name in ('record','selection','allowance'):
        data[name]=steer_audit.verify(name)
        data['commands'].append('python3 -B oracle/steer_audit.py '+name)
    import selection_extra
    data['selection_followups']=selection_extra.run()
    data['commands'].append('python3 -B oracle/selection_extra.py')
    paths=[Path('order'),Path('check.sh')]+[Path('oracle')/s for s in
           ('check.py','suite.py','replay.py','cases.in','harvest.rs','adapter/catalog.rs','project.js')]
    records=json.loads(Path('oracle/check-inputs.json').read_text())
    assert records=={str(p):sweep.digest(p) for p in paths}
    data['driver_hashes']='oracle/check-inputs.json'
    return data

def integration(tree):
    import integration as overlay, report, extended
    work=c.work
    overlay.suite(tree,work,False)
    overlay.suite(tree,work,True)
    exe=re.search(r'Running unittests src/lib.rs \((.*)\)',(work/'adapter.log').read_text())[1]
    report.controls(work,Path(exe))
    extended.run(tree,work)
    extended.run(tree,work,True)
    extended.live(work)
    import bypass
    results=report.collect(work)
    bypass.run(tree,work)
    return results

def publish(evidence,results):
    from extended import extended_filters
    stats=lambda cases:{k:len(v) for k,v in cases.items()}
    summary={k:stats(results[k]) for k in ['stock','adapter']}
    summary.update(command=results['command'],different_failures=results['different_failures'],
                   negative_controls=results['negative_controls'],case_log='oracle/integration.json',
                   additional_adapter_only=results['additional_adapter_only'],
                   outer_owner=stats(results['outer_owner']['cases']),dependent=None,achieved=False)
    summary['full_graph']=stats(results['full_graph']['cases'])
    summary['full_graph_calls']=sorted(set().union(*results['full_graph']['calls'].values()))
    summary['live_targets']=stats(results['live_targets']['cases'])
    summary['live_command']=' '.join(c.cargo+['tests::followup::declared_unavailable_exit_is_skipped_and_other_nonzero_exits_fail','--test-threads=1'])
    summary['owner_command']=' '.join(c.cargo+extended_filters())
    if 'retries' in results: summary['retries']={k:stats(v) for k,v in results['retries'].items()}
    import bypass
    entries=json.loads(Path('oracle/bypass.json').read_text())
    expected={name:test for names in bypass.targets.values() for name,test in names.items()}
    assert {k:v['test'] for k,v in entries.items()}==expected
    summary['body_controls']=dict(command='python3 -B oracle/bypass.py',sampled=len(entries),
                                  refused=sum(x['status']=='refused' for x in entries.values()))
    evidence['rung3']=summary
    evidence['passed']=bool(results['matched']) and not summary['outer_owner']['FAILED'] and not summary['full_graph']['FAILED'] and not summary['live_targets']['FAILED']
    evidence['passed'] &= summary['body_controls']['refused']==len(entries)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(summary,flush=True)
    if not evidence['passed']: raise SystemExit('Differences recorded in oracle/failures.log')
