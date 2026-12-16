"""Test-only original-body controls for the full overlay. Never edit a test."""
import json,os,subprocess
from pathlib import Path
import check as c
from adapter.install import replace
from extended import prepare
from report import hits

tier='a_run_takes_only_its_tier_and_records_it'
subset='subset_keeps_whole_commands_and_required_publishers'
live='declared_unavailable_exit_is_skipped_and_other_nonzero_exits_fail'
targets={
    'hourly.rs':{
        'commands_in':subset,'one_browser':'a_record_from_before_the_browser_pool_reads',
        'worker_count':'missing_processor_queries_are_refused','from_counts':tier,
        'hourly_on':'subset_refuses_every_unheld_unit_before_dispatch','live_targets':live,
        'source_key':tier,'shared_preparation':tier,'admitted_preparation':tier,
        'record_error':'hourly_records_keep_generated_reasons_with_large_logs',
    },
    'hourly/subset.rs':{
        'record_stem':tier,'runs':'each_tier_selects_its_rows_and_a_selection_ignoring_the_tier_is_refused',
        'label':tier,'record_directory':tier,'select':subset,'closure':'closure_visits_only_requests',
    },
    'hourly/deadlines.rs':{
        'for_row':'hourly_limits_use_wall_readings','announce':tier,'setting':tier,
    },
}

def body(text,name):
    assert text.count('fn '+name+'(')==1,name
    at=text.index('{',text.index('fn '+name+'('))+1
    end=at
    depth=1
    while depth:
        depth+=(text[end]=='{')-(text[end]=='}')
        end+=1
    return text[at:end-1]

def install(tree,dest):
    for filename,names in targets.items():
        relative=Path('loop/src')/filename
        stock=(tree/relative).read_text()
        path=dest/relative
        source=path.read_text()
        for name in names:
            rust=body(stock,name)
            k=body(source,name)
            assert rust!=k,name
            ns='super::' if '/' in filename else ''
            wrapped=f'''if std::env::var("LO_RUST_BODY").as_deref() == Ok("{name}") {{
{rust}
}} else {{
    {ns}lo_port::hit("entry_{name}");
{k}
}}'''
            source=replace(source,name,wrapped)
        path.write_text(source)

def run(tree,work):
    dest=prepare(tree,work,True)
    install(tree,dest)
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'owner-target'),EXACT_HOURLY_WORKERS='2',EXACT_HOURLY_TEST_THREADS='1',CARGO_PROFILE_TEST_DEBUG='0')
    log=work/'bypass-build.log'
    with log.open('w') as f:
        p=subprocess.run(c.cargo[:-1]+['--no-run','--message-format=json'],cwd=dest,env=env,stdout=f,stderr=subprocess.STDOUT)
    items=[json.loads(row) for row in log.read_text().splitlines() if row.startswith('{"reason"')]
    for item in items:
        if item['reason']=='compiler-message' and item['message']['level']=='error':
            print(item['message']['rendered'][:1000])
    assert p.returncode==0
    exe=next(v['executable'] for v in items if v.get('executable') and v['target']['name']=='exact_loop')
    result={}
    baseline={}
    for names in targets.values():
        for name,test in names.items():
            def call(label):
                path=work/('probe-'+(label or 'baseline')+'.tsv')
                path.write_text('')
                out=path.with_suffix('.log')
                with out.open('w') as f:
                    p=subprocess.run([exe,test,'--test-threads=1'],cwd=dest/'loop',env=dict(env,LO_RUST_BODY=label,LO_DISPATCH_LOG=str(path)),stdout=f,stderr=subprocess.STDOUT)
                assert p.returncode==0 and '1 passed; 0 failed' in out.read_text(),out.read_text()[-750:]
                return set().union(*hits(path).values())
            if test not in baseline: baseline[test]=call('')
            mark='entry_'+name
            if mark not in baseline[test]:
                print(name,'unreached',flush=True)
                result[name]=dict(test=test,status='unreached')
                continue
            assert mark not in call(name)
            result[name]=dict(test=test,status='refused')
            print(name,'refused',flush=True)
    Path('oracle/bypass.json').write_text(json.dumps(result,indent=2)+'\n')
    return result

if __name__=='__main__': run(Path(os.environ['RUST_TREE']),c.work)
