"""Preserve all failures from the pinned suite, including pre-existing ones."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

def summary(output):
    contract,dep=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',output,
                          maxsplit=1,flags=re.M)
    def counts(text):
        results=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',text,re.M)
        assert results
        return dict(zip(('passed','failed','ignored'),[sum(map(int,col)) for col in zip(*results)]))
    rows=sorted(re.findall(r'^test (.*?) \.\.\. FAILED$',output,flags=re.M))
    focus=sorted(re.findall(r'^test ((?:modules|module_events|shape_cycles|shape_schema)::.*?) \.\.\. ok$',contract,re.M))
    return dict(contract=counts(contract),dependent=counts(dep),failed=rows,assigned=focus)

def compare_failures(w,evidence):
    # Classify the actual panic message. A different assertion in one
    # of these tests is still an ordinary added or removed failure.
    failures=[]
    timing={}
    for entry in evidence['rungs']['3']:
        output=(w/(entry['name']+'.log')).read_text(errors='replace')
        assert all(entry[k]==v for k,v in summary(output).items())
        failures.append(set(entry['failed']))
        for name,block in re.findall(r'^---- (.*?) stdout ----\n(.*?)(?=\n\n---- |\n\nfailures:)',output,re.M|re.S):
            message=block.strip().split("\n")[-1]
            if ((name.endswith('::a_worst_case_write_is_checked_within_the_budget')
                 and re.search(r'\d+(?:\.\d+)?(?:ms|µs|ns|s)$',message)) or
                message.startswith('hostless preview verification should take < ')):
                timing[name]=message
    a,b=failures
    evidence['new_failures']=sorted(b-a)
    evidence['removed_failures']=sorted(a-b)
    evidence['timing_delta']=sorted((a^b) & timing.keys())
    evidence['timing_messages']={name:timing[name] for name in evidence['timing_delta']}
    evidence['other_delta']=sorted((a^b) - timing.keys())

def records_probe(w,oracle,env,entry):
    # Use the pinned test's module declaration for both builds. Stage a
    # separate crate root so the test sources and counts remain untouched.
    original=(w/'modules.rs').read_text().split('mod tests {',1)[1]
    fixture=original[original.index('let span ='):original.index('let call_stmt =')]
    code=(oracle/'records.rs').read_text().replace('// MODULE_FIXTURE',fixture)
    outputs=[]
    trace=Path(tempfile.mkdtemp(prefix='records-',dir=w))
    env=dict(env,CLI_MODULE_TRACE=str(trace))
    commands=[]
    for group,folder in [('stock',w),('installed',w/'tree/contract/cli/src')]:
        (folder/'records_probe.rs').write_text(code)
        name='probe_'+group
        args=(w/'native.args').read_text().replace('native.rs\n-o\nnative\n',
                str((folder/'records_probe.rs').relative_to(w))+'\n-o\n'+name+'\n')
        if group=='installed':
            args+='--cfg\ncheck_adapter\n'
        (w/(name+'.args')).write_text(args)
        cmd=['rustc','@'+name+'.args']
        subprocess.run(cmd,cwd=w,env=env,check=True)
        outputs.append(subprocess.check_output(['./'+name],cwd=w,env=env))
        commands.append(' '.join(cmd)+' && ./'+name)
    called=(trace/'4').is_file() and (trace/'4').read_bytes()==b'returned'
    entry['records_probe']=dict(commands=commands,matches_stock=outputs[0]==outputs[1],
                                completed_k_call=called)
    return called and outputs[0]==outputs[1]

def integrate(w,oracle,target,evidence,clean):
    parent=oracle.parents[1]/'oracle/adapter'
    assert (parent/'integrate.py').is_file()
    fixtures=target.parent/'module-fixtures'
    fixtures.mkdir(exist_ok=True,parents=True)
    env=dict(os.environ,CLI_WORK=str(w),CARGO_TARGET_DIR=str(w/'tree/target'),TMPDIR=str(fixtures))
    env.pop('RUSTC_WRAPPER',None)
    command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
    records=[]
    for name in ['stock','adapter']:
        if name=='stock':
            stage=[sys.executable,parent/'integrate.py','stock']
        else:
            stage=[sys.executable,oracle/'adapter/install.py']
            # Cargo's wrapper only supplies rustc with the binding search
            # path. The dependent's rustdoc must find the same transitive rlib.
            env['RUSTDOCFLAGS']=(env.get('RUSTDOCFLAGS','')+' -L dependency='+str(w)).strip()
            trace=Path(tempfile.mkdtemp(prefix='calls-',dir=w))
            env['CLI_MODULE_TRACE']=str(trace)
            env['RUSTC_WRAPPER']=str(parent/'compiler.py')
        print('suite',name,flush=True)
        subprocess.run(stage,cwd=w,env=env,check=True)
        for f in ('modules','module_events','shape_schema'):
            (w/'tree/contract/cli/src'/(f+'.rs')).touch()
        with (w/(name+'.log')).open('wb') as dest:
            proc=subprocess.run(command,cwd=w/'tree',stdout=dest,stderr=subprocess.STDOUT,env=env)
        output=(w/(name+'.log')).read_text(errors='replace')
        entry=dict(name=name,command=' '.join(command),exit=proc.returncode,
                   stage=clean(' '.join(map(str,stage))),cwd='$WORK/tree')
        evidence['rungs']['3'].append(entry)
        if proc.returncode:
            entry['error']=clean(output[-400:])
        details=summary(output)
        entry.update(details)
        if name=='adapter':
            entry['rustdocflags']=clean(env['RUSTDOCFLAGS'])
            expected={0,2,3,6}
            seen={int(f.name) for f in trace.iterdir() if f.read_bytes()==b'returned'}
            entry.update(k_operations=sorted(seen),missing_operations=sorted(expected-seen))
            print('Observed K operations',sorted(seen),flush=True)
        records.append(details)
        print(name,details['contract'],details['dependent'],flush=True)
    probed=records_probe(w,oracle,env,entry)
    print('Installed records match stock and called K',probed,flush=True)
    a,b=records
    compare_failures(w,evidence)
    return (probed and not entry['missing_operations'] and a['assigned']==b['assigned']
            and not any(x['exit'] or x['failed'] for x in evidence['rungs']['3'])
            and a['contract']==b['contract'] and a['dependent']==b['dependent'])
