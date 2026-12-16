"""Rebuild stock first. Keep stock failure and adapted failure separately."""
import os,re,shutil,subprocess
from pathlib import Path
import capture,live,profiles,stage,controls
from adapter import install

tests=['ibex_app_calls','local_modules','pages_engine','surface_messages']
flags='--cfg exact_native --cfg exact_typography --cfg exact_app_calls --cfg exact_canvas_images'
def exercise(tmp,rust,report):
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    tree=target/'data-tree'
    # Own only this scratch copy. Never replace the reference.
    assert tree.resolve()!=rust.resolve() and target in tree.resolve().parents
    marker=tree/'.ce-data-stock'
    if tree.exists():
        assert marker.read_text().strip()==report['rust']
        stage.restore(tree,rust)
    else:
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
        marker.write_text(report['rust'])
    for f in (rust/'engine/core-engine/src').rglob('*.rs'):
        assert f.read_bytes()==(tree/f.relative_to(rust)).read_bytes(),f
    package=tree/'engine/core-engine'
    env=dict(os.environ,RUSTFLAGS=flags,CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0',
             CE_DATA_LIB=str(tmp),RUST_TEST_THREADS='2',LEAN_NUM_THREADS='2')
    trace=tmp/'witness.log'
    if trace.exists(): trace.unlink()
    observations=tmp/'cases.log'
    observations.unlink(missing_ok=True)
    record=report['integration']={'RUSTFLAGS':flags,'runs':{}}
    def cargo(label,selectors,worker=False,skip=None,fixture=False):
        args=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-core-engine']
        if worker: args+=['-p','exact-engine-worker']
        args+=['--features','exact-core-engine/app-modules,exact-core-engine/ibex-carrier']+selectors
        e=env.copy()
        if label=='stock-observed': e['CE_CAPTURE']=str(observations)
        if label=='adapter': e['CE_DATA_TRACE']=str(trace)
        if skip: e['CE_DATA_SKIP']=skip
        print(label,' '.join(args),flush=True)
        p=subprocess.run(args,cwd=tree,env=e,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        out=p.stdout
        (tmp/(label+'.log')).write_text(out)
        runs=record['runs'][label]={'cmd':' '.join(args),'exit':p.returncode}
        if skip: runs['CE_DATA_SKIP']=skip
        counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',out)
        for i,k in enumerate(['passed','failed','ignored']):
            runs[k]=sum(int(row[i]) for row in counts)
        print(runs['passed'],'passed',runs['failed'],'failed',flush=True)
        runs['failures']=sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',out,re.M))
        if label.endswith('-oracle'):
            assert len(runs['failures'])==runs['failed']
            runs['panic']=re.findall(r'panicked at (semantics/difftest/src/mirror.rs:176:35:\ninsertion index .*?)\n',out)
            if p.returncode:
                assert runs['panic'] and len(runs['panic'])==runs['failed'],out[-1800:]
            else: assert runs['passed']
        elif fixture:
            m=re.search(r'error\[E0063\]: missing field .clipboard. in initializer of .Links.*?missing .clipboard.',out,re.S)
            assert m and 'body.expr:1:1' in m[0] and p.returncode!=0,out[-1600:]
            runs['blocker']=m[0]
        elif skip:
            assert p.returncode and runs['failed'] and 'panicked at' in out,out[-1600:]
        else:
            assert p.returncode==0 and runs['passed'] and not runs['failed'],out[-2000:]
        return out
    def vectors(label):
        log=cargo(label,['--test','ce_data','harvest_','--','--nocapture','--test-threads=1'])
        assert 'test harvest_callback_before_open ... ok' in log,log[-1000:]
        got=re.findall(r'(?:FACT|SAMPLE) .*',log)
        assert got==Path('oracle/live.tsv').read_text().splitlines(),got
    n=live.generate(package)
    assert n==report['live']['samples']
    selected=['--lib']+sum((['--test',t] for t in tests),[])
    vectors('stock-live')
    stock=cargo('stock',selected)
    cargo('stock-contract',['--test','contract'],fixture=True)
    cargo('stock-oracle',['--test','oracle','--','--test-threads=1'])
    profiles.exercise(tmp,tree,env,'stock',record,selected)
    capture.instrument(package)
    observed=list(capture.cases(package))
    cargo('stock-observed',selected+['--','--exact']+observed)
    assert record['runs']['stock-observed']['passed']==len(observed)
    assert capture.read(observations,package)==capture.ledger.read_text()
    stage.patch(tree,rust,tmp)
    install.witness(package)
    controls.check(tmp,package,record)
    paths=['src/kept_answers_tests.rs','tests/support/pages.rs']+['tests/'+t+'.rs' for t in tests]
    for name in paths:
        assert (package/name).read_bytes()==(rust/'engine/core-engine'/name).read_bytes()
    vectors('adapter-live')
    adapter=cargo('adapter',selected,worker=True)
    names=lambda s:set(re.findall(r'^test (\S+) \.\.\. ok$',s,re.M))
    assert names(stock)<=names(adapter)
    seen={}
    for line in trace.read_text().splitlines():
        case,method=line.rsplit(' ',1)
        seen.setdefault(case,set()).add(method)
    profiles.worker(trace,record)
    subjects={}
    for path in paths:
        source=(package/path).read_text()
        for case in re.findall(r'#\[test\]\s+fn (\w+)\(',source):
            if path.startswith('src'): case='kept_answers_tests::'+case
            assert case in names(stock) and case in seen,(path,case)
            subjects[case]=sorted(seen[case])
    assert subjects and set(subjects)==set(report['captured'])
    record['cases']=subjects
    record['engine_passed']=record['runs']['stock']['passed']
    record['worker_passed']=record['runs']['adapter']['passed']-record['runs']['stock']['passed']
    assert record['worker_passed']>0
    extra=sorted(t.stem for t in (package/'tests').glob('*.rs') if t.stem not in tests+['contract','ce_data','oracle'])
    cargo('adapter-extra',sum((['--test',t] for t in extra),[])+['--','--test-threads=1'])
    cargo('adapter-contract',['--test','contract'],fixture=True)
    cargo('adapter-oracle',['--test','oracle','--','--test-threads=1'])
    for suffix in ('oracle','contract'):
        assert record['runs']['stock-'+suffix]==record['runs']['adapter-'+suffix]
    assert sorted(record['runs']['stock-oracle']['panic'])==sorted(record['runs']['adapter-oracle']['panic'])
    for symbol,target,case in [
        ('ce_data_dispatch',None,'kept_conditional_304'),
        ('ce_data_turn_append',None,'type_from_host_and_clock'),
        ('ce_cancelled_work',None,'kept_conditional_304'),
        ('ce_data_host_request','surface_messages','chronobounce_post_message'),
        ('ce_data_host_updated','surface_messages','chronobounce_post_message'),
        ('ce_data_host_commit','surface_messages','chronobounce_post_message'),
        ('ce_data_visit_step',None,'type_from_host_and_clock'),
        ('ce_data_headers',None,'kept_conditional_304'),
        ('ce_data_surface_drain','surface_messages','chronobounce_post_message'),
        ('ce_data_surface_push','surface_messages','plant_life_post_message'),
        ('ce_publish_module_value','local_modules','live_samples_commit'),
        ('ce_drive_ibex_calls_with_fence','ibex_app_calls','core_engine_drives'),
        ('ce_set_surface_record','surface_messages','surface_record_enforces'),
        ('ce_deliver_reply','pages_engine','only_demand_advances'),
        ('ce_data_keep_bind',None,'kept_conditional_304')]:
        cargo('skip-'+symbol,(['--test',target] if target else ['--lib'])+[case],skip=symbol)
    profiles.exercise(tmp,tree,env,'adapter',record,selected)
