from pathlib import Path
import os, re, sys
from adapter.install import install

def counts(s):
    rows=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',s,re.M)
    return dict(zip(('passed','failed','ignored'),[sum(map(int,col)) for col in zip(*rows)]))

def suites(root,work,rust,run,report,reuse=False):
    helper=root.parent/'oracle/adapter'
    tree=work/'tree'
    env=os.environ.copy()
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
            if reuse: continue
            run(3,'copy',[sys.executable,helper/'integrate.py','stock','assertions'])
            for module in ['route_pages','vnext','assert_scenarios']:
                (tree/'contract/cli/src'/(module+'.rs')).touch()
        else:
            run(3,'link',['rustc','--edition=2024','--crate-name','cli_k','--crate-type=rlib','-O',
                 'abi/assertions.rs','-L','native=.','-lstatic=assertions','-o','libcli_k.rlib'])
            install(work,rust)
            env.update(CLI_WORK=str(work),RUSTC_WRAPPER=str(helper/'compiler.py'),
                RUSTDOCFLAGS=f'-L dependency={work} --extern cli_k={work}/libcli_k.rlib')
        s=run(3,stage,cmd,tree,env=env)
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
