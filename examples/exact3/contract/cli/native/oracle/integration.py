"""Use the lead's disposable tree and Rust wrapper. Keep original tests."""
import re
from collections import Counter
from group_runner import run, work, rust, repo, evidence, failures, clean
from adapter.install import install

helper=repo.parent/'oracle/adapter'
tree=work/'tree'
args=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
targeted=['cargo','test','--offline','--locked','-p','contract','--test','it','--','window_commands::','windows_shortcuts::','dataset::','--test-threads=2']

def summary(output):
    part=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',output,maxsplit=1,flags=re.M)
    assert len(part)==2, output[-1000:]
    results={}
    for name,text in zip(['contract','exact-agent-mcp'],part):
        # A stack abort may leave no summary line. Count observed verdicts only.
        rows=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',text,re.M)
        assert rows
        results[name]=dict(passed=sum(r=='ok' for _,r in rows),
            failed=sorted(n for n,r in rows if r=='FAILED'),
            ignored=sum(r=='ignored' for _,r in rows))
    results['aborts']=re.findall('fatal runtime error: .*',output)
    results['failed_targets']=re.findall(r'^error: test failed, to rerun pass `([^\n]+)`',output,re.M)
    results['diagnostics']=clean(output[-600:])
    return results

def suite(stage,log):
    if stage=='stock':
        run(3,'copy',['python3',helper/'integrate.py','stock','native'])
        (tree/'contract/cli/src/native.rs').touch()
        return {}
    (work/'bindings.rs').write_text('#[path="abi/words.rs"] pub mod words_abi;\n#[path="abi/walk.rs"] pub mod walk_abi;\n')
    run(3,'bindings',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
        'bindings.rs','-Lnative=.','-lstatic=words','-lstatic=walk','-o','libcli_k.rlib'])
    install(work,rust)
    return dict(CLI_WORK=str(work),RUSTC_WRAPPER=str(helper/'compiler.py'),
                RUSTDOCFLAGS='-L dependency='+str(work)+' --extern cli_k='+str(work/'libcli_k.rlib'))

def compare():
    results={}
    for stage in ('stock','adapted'):
        r=summary((work/(stage+'.log')).read_text())
        cases=(work/(stage+'_targeted.log')).read_text()
        r['native_cases']=sorted(re.findall(r'^test ((?:windows_shortcuts|window_commands|dataset)::\S+) \.\.\. ok$',cases,re.M))
        assert len(r['native_cases'])==13
        results[stage]=r
    old,new=results['stock'],results['adapted']
    for name in ('contract','exact-agent-mcp'):
        added=(Counter(new[name]['failed'])-Counter(old[name]['failed'])).elements()
        added=list(added)
        results[name+'_added']=sorted(added)
        if added or not new[name]['passed']: failures.append('new failures '+str(sorted(added)))
    if old['native_cases']!=new['native_cases']: failures.append('native integration')
    for field in ('failed_targets','aborts'):
        extra=list((Counter(new[field])-Counter(old[field])).elements())
        if extra: failures.append('additional '+field+' '+str(extra))
    # Compare names, including multiplicity. Reject a missing verdict even
    # if both Cargo processes abort and report the same failed targets.
    def verdicts(stage):
        text=(work/(stage+'.log')).read_text()
        return Counter(re.findall(r'^test (\S+) \.\.\. (?:ok|FAILED|ignored)',text,re.M))
    missing=list((verdicts('stock')-verdicts('adapted')).elements())
    results['missing_verdicts']=sorted(missing)
    if missing: failures.append('lost stock verdicts '+str(sorted(missing)))
    for stage in ('stock','adapted'):
        step,=[s for s in evidence['rungs']['3'] if s['name']==stage]
        outcome=results[stage]
        if step['exit'] and not outcome['failed_targets']:
            failures.append(stage+' unexplained suite failure')
        outcome['clean']=not (step['exit'] or outcome['aborts'] or outcome['failed_targets']
            or outcome['contract']['failed'] or outcome['exact-agent-mcp']['failed'])
    results['comparison_passed']=not failures
    results['rung3']=not failures and new['clean']
    evidence['rungs']['3'].append(results)

def suites():
    for stage in ('stock','adapted'):
        env=suite(stage,stage)
        run(3,stage,args,cwd=tree,exits=(0,101),**env)
        run(3,stage+'_targeted',targeted,cwd=tree,**env)
    compare()
