"""Test-only original-body controls for the full overlay. Never edit a test."""
import json,os,subprocess,re,hashlib
from pathlib import Path
import check as c

from extended import prepare
from report import hits

tier='a_run_takes_only_its_tier_and_records_it'
subset='subset_keeps_whole_commands_and_required_publishers'
live='declared_unavailable_exit_is_skipped_and_other_nonzero_exits_fail'
probe='lo_dispatch_contract'
targets={
    'hourly.rs':{
        'commands':probe,'record_run':tier,'unit_for':probe,
        'commands_in':subset,'one_browser':'a_record_from_before_the_browser_pool_reads',
        'worker_count':'missing_processor_queries_are_refused','from_counts':tier,
        'hourly_on':'subset_refuses_every_unheld_unit_before_dispatch','live_targets':live,
        'source_key':tier,'shared_preparation':tier,'admitted_preparation':tier,
        'record_error':probe,
    },
    'hourly/subset.rs':{
        'parse':probe,'name':probe,'records':probe,
        'record_stem':tier,'runs':'each_tier_selects_its_rows_and_a_selection_ignoring_the_tier_is_refused',
        'label':tier,'record_directory':tier,'select':subset,'closure':'closure_visits_only_requests',
    },
    'hourly/deadlines.rs':{
        'interrupted':probe,'from_string':probe,'record_failure':probe,'failed_output':probe,'for_dispatch':probe,
        'for_row':'hourly_limits_use_wall_readings','announce':tier,'setting':tier,
    },
}

# The innermost replacement receives credit only after a successful ABI return.
api=dict(commands="commands",commands_in="commands",one_browser="one_browser",record_run="record",
         unit_for="associate",worker_count="worker_error",from_counts="processor",hourly_on="step",
         live_targets="targets",source_key="source",shared_preparation="preparation",
         admitted_preparation="preparation",record_error="error",record_stem="record_stem",runs="runs",
         label="text",record_directory="text",select="resolve",closure="closure",parse="parse",
         name="text",records="text",interrupted="error",from_string="error",record_failure="failure",
         failed_output="failure",for_dispatch="wrapper",for_row="allowance",announce="bound",setting="option")

def methods(s):
    rows={}
    for m in re.finditer(r'\bfn (\w+)(?:<[^>\n]*>)?\(',s):
        name=m[1]
        if name=='from': name='from_string' if s.startswith('reason: String',m.end()) else 'from_str'
        assert name not in rows,name
        at=s.index('{',m.end())+1
        end=at
        depth=1
        while depth:
            depth+=(s[end]=='{')-(s[end]=='}')
            end+=1
        rows[name]=(at,end-1,s[at:end-1])
    return rows

def signature(text):
    return hashlib.sha256(text.encode()).hexdigest()

def routes(tree,dest):
    result={}
    for filename,names in targets.items():
        path=Path('loop/src')/filename
        before=methods((tree/path).read_text())
        after=methods((dest/path).read_text())
        assert before.keys()==after.keys()
        changed={k for k in before if before[k][2]!=after[k][2]}
        assert changed==set(names),(filename,changed^set(names))
        result.update({k:signature(after[k][2]) for k in names})
    assert result.keys()==api.keys()
    for helper in ['lo_port.rs','catalog.rs']:
        result[helper]=signature((dest/'loop/src/hourly'/helper).read_text())
    return result

def install(tree,dest):
    expected=json.loads(Path('oracle/routes.json').read_text())
    observed=routes(tree,dest)
    def gate(entries):
        if entries!=expected: raise ValueError('installed adapter or projection changed')
    gate(observed)
    for filename,names in targets.items():
        relative=Path('loop/src')/filename
        stock=methods((tree/relative).read_text())
        path=dest/relative
        source=path.read_text()
        table=methods(source)
        for name in sorted(names,key=lambda k:table[k][0],reverse=True):
            rust=stock[name][2]
            a,b,k=table[name]
            # A call whose result is discarded still reaches the FFI probe.
            # Separately reject an appended original answer at the source gate.
            try:
                gate({**observed,name:signature('let _ = (||{'+k+'})();'+rust)})
            except ValueError: pass
            else: raise AssertionError(name+' accepted a discarded result')
            ns='super::' if '/' in filename else ''
            wrapped=f"""if std::env::var("LO_RUST_BODY").as_deref() == Ok("{name}") {{
{rust}
}} else {{
    let _scope={ns}lo_port::enter("{name}");
{k}
}}"""
            source=source[:a]+wrapped+source[b:]
        path.write_text(source)
    folder=dest/'loop/src/hourly'
    rows=(folder/'platform_tests.rs').read_text().split('fn hourly_partition_keeps_the_order_of_commands_and_grouped_rows()')[1].split('r#"')[1].split('"#')[0]
    (folder/'dispatch_rows.txt').write_text(rows)
    for path,extra in [(folder.with_suffix('.rs'),'probe'),(folder/'lo_port.rs','monitor')]:
        with path.open('a') as f: f.write('\n'+Path('oracle/'+extra+'.in').read_text())
    path=folder/'dispatch.rs'
    def log(match):
        return match[0]+'\n    crate::hourly::lo_port::returned("'+match[1]+'");'
    path.write_text(re.sub(r'let st = unsafe \{ laser_lo_dispatch_(\w+)\(.*\n    LaserError::from_status\(st\)\?;',log,path.read_text()))

def run(tree,work):
    import overflow
    overflow.run(tree,work)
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
            mark='ffi_'+name+'_'+api[name]
            if mark not in baseline[test]:
                print(name,'unreached',flush=True)
                result[name]=dict(test=test,status='unreached')
                continue
            assert mark not in call(name)
            result[name]=dict(test=test,status='refused',api=api[name])
            print(name,'refused',flush=True)
    import catalog_coverage
    catalog_coverage.verify(work)
    Path('oracle/bypass.json').write_text(json.dumps(result,indent=2)+'\n')
    return result

if __name__=='__main__': run(Path(os.environ['RUST_TREE']),c.work)
