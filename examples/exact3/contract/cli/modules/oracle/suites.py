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
            expected={0,2,3,4,6}
            seen={int(f.name) for f in trace.iterdir() if f.read_bytes()==b'returned'}
            entry.update(k_operations=sorted(seen),missing_operations=sorted(expected-seen))
            print('Observed K operations',sorted(seen),flush=True)
        records.append(details)
        print(name,details['contract'],details['dependent'],flush=True)
    a,b=records
    evidence['new_failures']=sorted(set(b['failed'])-set(a['failed']))
    evidence['removed_failures']=sorted(set(a['failed'])-set(b['failed']))
    # Attribute timing changes separately without ever accepting a failed suite.
    timing={'forma_rows_check::a_worst_case_write_is_checked_within_the_budget'}
    delta=set(a['failed'])^set(b['failed'])
    evidence['timing_delta']=sorted(delta & timing)
    evidence['other_delta']=sorted(delta - timing)
    return (not entry['missing_operations'] and a['assigned']==b['assigned']
            and not any(x['exit'] or x['failed'] for x in evidence['rungs']['3'])
            and a['contract']==b['contract'] and a['dependent']==b['dependent'])
