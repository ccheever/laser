from pathlib import Path
import os, re, sys
from adapter.install import install
from runtime import link_source, fresh, controls, save_stock

def counts(s):
    rows=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',s,re.M)
    return dict(zip(('passed','failed','ignored'),[sum(map(int,col)) for col in zip(*rows)]))

def suites(root,work,rust,run,report):
    helper=root.parent/'oracle/adapter'
    tree=work/'tree'
    env=os.environ.copy()
    for control in ('CLI_OMIT_BINDING','CLI_RETURN_DIR','CLI_CHANGE_ID','CLI_CHANGE_QUERY','CLI_CHANGE_ROUTE'):
        env.pop(control,None)
    env['CARGO_TARGET_DIR']=str(tree/'target')
    fixtures=work.parent.parent/'fixtures'
    fixtures.mkdir(exist_ok=True)
    env['TMPDIR']=str(fixtures)
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
    names=re.findall(r'#\[test\]\s+fn (\w+)\(', (rust/'contract/cli/tests/it/static_data_pages.rs').read_text())
    required=['static_data_pages::'+n for n in names]+['assert_scenarios::tests::pure_scenario_act_reads_pre_action_snapshot_not_pending_writes']
    results={}
    for stage in ['stock','adapted']:
        if stage=='stock':
            run(3,'copy',[sys.executable,helper/'integrate.py','stock','assertions'])
            for module in ['route_pages','vnext','assert_scenarios']:
                (tree/'contract/cli/src'/(module+'.rs')).touch()
        else:
            link_source(work,report['bindings'])
            env['CLI_RETURN_DIR']=str(fresh(work,'adapted'))
            run(3,'link',['rustc','--edition=2024','--crate-name','cli_k','--crate-type=rlib','-O',
                 'suite_bindings.rs','-L','native=.','-lstatic=assertions','-o','libcli_k.rlib'])
            install(work,rust)
            env.update(CLI_WORK=str(work),RUSTC_WRAPPER=str(helper/'compiler.py'),
                RUSTDOCFLAGS=f'-L dependency={work} --extern cli_k={work}/libcli_k.rlib')
        s=run(3,stage,cmd,tree,env=env)
        if stage=='stock': originals=save_stock(work,s)
        e=report['rungs']['3'][-1]
        parts=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',s,maxsplit=1,flags=re.M)
        e.update(contract=counts(parts[0]),dependent=counts(parts[-1]) if len(parts)==2 else {},
                 failures=re.findall(r'^test (.*?) \.\.\. FAILED$',s,re.M))
        e['required_passed']=[n for n in required if 'test '+n+' ... ok' in s]
        if len(e['required_passed'])!=len(required) or not e['dependent'].get('passed'):
            report['failed_steps'].append(stage+' missing assigned or dependent tests')
        results[stage]=e
        print(stage,e['contract'],e['dependent'],flush=True)
    if 'stock' in results:
        delta={}
        for key in ('failures','required_passed'):
            a=set(results['stock'][key])
            b=set(results['adapted'][key])
            delta[key]=dict(added=sorted(b-a),removed=sorted(a-b))
        report['integration_delta']=delta
        compare_output(work,report)
        compare_suites(results,report)
        controls(work,env,report,run,results,originals)

def compare_suites(results,report):
    # Never excuse a build failure, a missing test, a new failure, or
    # a failed dependent. Preserve both Cargo exits and full case names.
    stock,adapted=results['stock'],results['adapted']
    matching=(stock['contract']==adapted['contract']
              and stock['dependent']==adapted['dependent']
              and stock['dependent'].get('failed')==0
              and sorted(stock['failures'])==sorted(adapted['failures'])
              and stock['exit']==adapted['exit']
              and all(row['exit']==(101 if row['failures'] else 0)
                      and len(row['failures'])==row['contract'].get('failed')
                      and row['panic_names']==len(row['failures'])
                      and row['product_picker'] for row in (stock,adapted))
              and not report['integration_delta']['panic_headers']['location_changed'])
    report['integration_delta']['matched_stock']=matching
    if not matching:
        report['failed_steps'].append('suite comparison')
    elif stock['exit']==101:
        # The gate checks parity. These failures still block rung 3.
        report['baseline_failures']=stock['failures']
        for stage in results:
            if stage in report['failed_steps']: report['failed_steps'].remove(stage)

def compare_output(work,report):
    """Distinguish equal failed names from identical panic locations and text."""
    panics={}
    for entry in report['rungs']['3']:
        stage=entry['name']
        if stage not in ('stock','adapted'):
            continue
        log=(work/(stage+'.log')).read_text(errors='replace')
        entry['failure_summaries']=re.findall(r'^test result: FAILED.*',log,re.M)
        entry['product_picker']='test llp1223_002::llp1223_pure_component_state_asserts ... ok' in log
        entry['unused']=re.findall(r'^warning: unused (?:import|dependency).*',log,re.M)
        raw=re.findall(r"^thread '(.+?)' \(\d+\) panicked at (.*?):\n([^\n]*)",log,re.M)
        panics[stage]={name:(where,msg) for name,where,msg in raw}
        entry['panic_names']=len(panics[stage])
    a,b=panics['stock'],panics['adapted']
    common=a.keys() & b.keys()
    report['integration_delta']['panic_headers']=dict(
        added=sorted(b.keys()-a.keys()),removed=sorted(a.keys()-b.keys()),
        location_changed=sorted(n for n in common if a[n][0]!=b[n][0]),
        first_message_line_changed=sorted(n for n in common if a[n][1]!=b[n][1]))
