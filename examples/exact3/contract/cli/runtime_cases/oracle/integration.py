"""Exercise the real CLI and dependent on the same scratch tree before and after installation."""
import json,os,re,runpy,shutil,subprocess
from pathlib import Path
from adapter import install,workspace

command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
pattern=r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)'

def results(work,stage,opts):
    log=(work/(stage+'.log')).read_text()
    code=int((work/(stage+'.status')).read_text())
    recovery=runpy.run_path('../locations/oracle/recover.py')['recover']
    retry=recovery(log,work/'tree',opts,work/(stage+'.recovery'))
    sections=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',log,maxsplit=1,flags=re.M)
    assert len(sections)==2, log[-900:]
    sections[0]+='\n'+retry
    result=dict(command=' '.join(command),exit=code,aborts=re.findall(r'^ABORT .*$',retry,re.M),
                recovered=len(re.findall(pattern,retry,re.M)),targets=re.findall(r'^error: .*rerun pass (.*)$',log,re.M))
    for pkg,part in zip(('contract','exact-agent-mcp'),sections):
        tests=re.findall(pattern,part,re.M)
        result[pkg]=dict(passed=sum(s=='ok' for n,s in tests),ignored=sum(s=='ignored' for n,s in tests),
                         failed=sorted(n for n,s in tests if s=='FAILED'))
    logs=log+'\n'+retry
    failures=[]
    for target in re.split(r'^ +Running ',logs,flags=re.M):
        details=re.search(r'^---- (.*?) stdout ----\n([\s\S]+?)(?=\n---- |\nfailures:|\Z)',target,re.M)
        if details:
            lines=details[2].replace(str(work),'$WORK').strip().splitlines()
            failures.append([details[1],*[line[:260] for line in lines[:8]]])
    result['failure_samples']=failures
    result['stack_output']=re.findall(r'^.*(?:overflowed its stack|fatal runtime error: stack overflow).*$',logs,re.M)[:2]
    print(stage,{k:(v['passed'],len(v['failed']),v['ignored']) for k,v in result.items() if isinstance(v,dict)},result['aborts'],flush=True)
    assert result['exact-agent-mcp']['passed'] and result['contract']['passed']
    return result

def suite(work,stage,opts):
    with (work/(stage+'.log')).open('w') as out:
        p=subprocess.run(command,cwd=work/'tree',env=opts,stdout=out,stderr=subprocess.STDOUT)
    (work/(stage+'.status')).write_text(str(p.returncode))
    return results(work,stage,opts)

def focused(work,opts,run,names):
    artifacts=run('adapted_artifacts',['cargo','test','--offline','--locked','-p','contract','--test','it','--test','behavior',
                                          '--no-run','--message-format=json'],work/'tree',env=opts)
    bins={}
    for row in map(json.loads,artifacts.splitlines()):
        if row.get('executable') and row['target']['name'] in ('it','behavior'):
            bins[row['target']['name']]=row['executable']
    hits=work/'witness'
    if hits.exists():shutil.rmtree(hits)
    hits.mkdir()
    outputs=[]
    groups={}
    probe=dict(opts,RC_HITS=str(hits),LOC_TRACE=str(hits))
    for binary in ['behavior','it']:
        selected=[]
        for name in names:
            if name.startswith('behavior::'):
                if binary=='behavior':selected.append(name.split('::')[1])
            elif name.startswith(('duo_lab::','conditional_attribute_selection::'))==(binary=='behavior'):
                selected.append(name)
        args=[bins[binary],'--exact','--test-threads=1',*selected]
        log=run('focus_'+binary,args,work/'tree/contract/cli',env=probe)
        assert sorted(n for n,s in re.findall(pattern,log,re.M) if s=='ok')==sorted(selected)
        outputs+=selected
        groups[binary]=selected
    seen=sorted(p.name for p in hits.iterdir())
    assert {'ce_sample','ce_dispatch_node_event','ce_dev_style_snapshot_map_back','ce_drain_session_commands','ce_snapshot_named',
            'cs_lex','cs_steps_parse','ct_checks_cycles','cli_runtime_compile','cli_runtime_lookup','cli_runtime_preorder','cli_loc_selections',
            'cli_tests_json','cli_source_map_selection_table','cli_proof_render'}<=set(seen),seen
    return artifacts,dict(cases=sorted(outputs),bindings=seen,_bins=bins,_groups=groups)

def compare(report):
    a,b=report['stock'],report['adapted']
    report['extra_targets']=sorted(set(b['targets'])-set(a['targets']))
    old=set(a['contract']['failed'])
    new=set(b['contract']['failed'])
    report.update(only_stock=sorted(old-new),only_adapted=sorted(new-old))
    report['rung3_passed']=a['exit']==b['exit']==0 and not new and not b['aborts']
    assert b['exact-agent-mcp']['failed']==a['exact-agent-mcp']['failed']==[]
    assert b['exact-agent-mcp']['passed']==a['exact-agent-mcp']['passed']

def controls(work,opts,focused):
    """Refuse the loss of each binding seen in an unmodified, passing run."""
    results=[]
    for f in focused['bindings']:
        for binary in ['behavior','it']:
            pkg=work/'tree/contract/cli'
            exe=focused['_bins'][binary]
            group=focused['_groups'][binary]
            args=[exe,'--exact','--test-threads=1',*group]
            with (work/('skip-'+f+'-'+binary+'.log')).open('w') as log:
                result=subprocess.run(args,cwd=pkg,env=dict(opts,RC_SKIP=f,LOC_SKIP=f),
                                      stdout=log,stderr=subprocess.STDOUT)
            if result.returncode:
                data=(work/('skip-'+f+'-'+binary+'.log')).read_text()
                assert 'ContractViolation' in data and 'FAILED' in data,(f,data[-350:])
                results.append(f)
                break
        else:
            raise AssertionError('missing binding accepted '+f)
    del focused['_bins'],focused['_groups']
    return results
