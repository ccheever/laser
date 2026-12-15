from collections import Counter
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
from overlay import prepare
from instrument import entries

CMD=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-core-plan','-p','exact-core-cost','--','--test-threads=2']

SKIP=CMD+['--exact','sites_audit::entries']
COMPILE=CMD[:CMD.index('--')]+['--no-run']

def execute(rust,work,mode):
    dest=prepare(rust,work,mode)
    # Omit debug symbols from the large test executables. Keep the
    # standard test profile, assertions, overflow checks and test set.
    env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',SITES_ABI=str(work/'abi'),EXACT_CORE_PLAN_CENSUS_OUTPUT=str(work/(mode+'.tsv')))
    env.pop('CP_HARVEST',None)
    env.pop('CP_FORCE_SKIP',None)
    env['CP_ENTRIES']=str(work/(mode+'.entries'))
    Path(env['CP_ENTRIES']).unlink(missing_ok=True)
    if mode=='adapter':
        env['CP_GENERATED']=str(work/'generated.tsv')
        Path(env['CP_GENERATED']).unlink(missing_ok=True)
    if mode=='probe':
        # Build dependencies may run admission from Cargo build scripts.
        # Let these finish before activating the test observer.
        with (work/'compile.log').open('w') as stream:
            result=subprocess.run(COMPILE,env=env,cwd=dest,stdout=stream,stderr=subprocess.STDOUT)
        (work/'compile.exit').write_text(str(result.returncode))
        result.check_returncode()
        traces=work/'traces'
        if traces.exists(): shutil.rmtree(traces)
        traces.mkdir()
        env['CP_HARVEST']=str(traces)
    log=work/(mode+'.full.log')
    Path(env['EXACT_CORE_PLAN_CENSUS_OUTPUT']).unlink(missing_ok=True)
    with log.open('w') as stream:
        result=subprocess.run(CMD,env=env,cwd=dest,stdout=stream,stderr=subprocess.STDOUT)
    (work/(mode+'.exit')).write_text(str(result.returncode))
    if mode=='adapter':
        env.update(CP_FORCE_SKIP='1',CP_ENTRIES=str(work/'skip.entries'))
        Path(env['CP_ENTRIES']).unlink(missing_ok=True)
        with (work/'skip.log').open('w') as stream:
            skipped=subprocess.run(SKIP,env=env,cwd=dest,stdout=stream,stderr=subprocess.STDOUT)
        (work/'skip.exit').write_text(str(skipped.returncode))
    return result.returncode

def result(work,mode):
    data=(work/(mode+'.full.log')).read_text()
    report=dict(mode=mode,environment={'CARGO_PROFILE_TEST_DEBUG':'0'},command=' '.join(CMD),cwd='$BUILD/overlay',exit=int((work/(mode+'.exit')).read_text()))
    if mode=='probe' and (work/'compile.exit').exists():
        report.update(precompile=' '.join(COMPILE),precompile_exit=int((work/'compile.exit').read_text()))
    outcomes=Counter()
    counts={}
    package=None
    for line in data.splitlines():
        if line.strip().startswith(('Running ', 'Doc-tests ')):
            if 'core_cost' in line or 'engine/core-cost/' in line or 'exact-core-cost' in line:
                package='exact-core-cost'
            else:
                package='exact-core-plan'
        if m:=re.match(r'^test (.*?) \.\.\. (ok|FAILED|ignored)',line):
            outcomes[(package,m[1],m[2])]+=1
        if m:=re.match(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',line):
            c=counts.setdefault(package,Counter())
            c.update(dict(zip(('passed','failed','ignored'),map(int,m.groups()))))
    report.update(packages=counts,failures=[t for pkg,t,status in outcomes if status=='FAILED'])
    path=work/(mode+'.tsv')
    if path.exists():
        report['census_sha256']=hashlib.sha256(path.read_bytes()).hexdigest()
        report['census_first_line']=path.read_text().splitlines()[0]
    if report['exit']:
        report['diagnostics']=[
            re.sub(r' \(\d+\) panicked', ' panicked', line.replace(str(work),'$BUILD'))
            for line in data.splitlines()
            if 'census differs at line' in line or line.startswith('error') or 'panicked at' in line
        ]
        if not counts: print(data[-1700:])
    return report,outcomes

def audit(work):
    from instrument import READERS
    names=entries()
    answers=[]
    for mode in ('probe','adapter','skip'):
        path=work/(mode+'.entries')
        rows=[line.split('\t',1) for line in path.read_text().splitlines()]
        assert sorted(name for name,value in rows)==names
        answers.append(dict(rows))
    reference,actual,skipped=answers
    mismatch=[name for name in names if reference[name]!=actual[name]]
    if mismatch:
        for name in mismatch: print(name,reference[name],actual[name])
    data=(work/'skip.log').read_text()
    missing=re.findall(r'^missing K returns (.+)$',data,re.M)
    refused=sorted(missing[0].strip().split(',')) if len(missing)==1 else []
    exit_code=int((work/'skip.exit').read_text())
    row=dict(environment={'CARGO_PROFILE_TEST_DEBUG':'0'},command='CP_FORCE_SKIP=1 '+' '.join(SKIP),exit=exit_code,
             entries=len(actual),mismatch=mismatch,skipped=len(skipped),refused=refused,
             digest=hashlib.sha256((work/'adapter.entries').read_bytes()).hexdigest())
    ok=(not mismatch and exit_code!=0 and refused==names and
        'test sites_audit::entries ... FAILED' in data)
    generated={}
    for line in (work/'generated.tsv').read_text().splitlines():
        name,n,negative=line.split('\t')
        generated[name]=dict(compared=int(n),negative=int(negative))
    row['generated']=generated
    ok &= sorted(generated)==sorted(READERS) and all(
        x['compared']>=1_000_000 and 0<x['negative']<x['compared'] for x in generated.values())
    row['audit_passed']=ok
    return row,ok


def collect(work,evidence):
    passed=True
    for mode in ['stock','probe','adapter']:
        row,outcomes=result(work,mode)
        if mode=='stock':
            original=outcomes
            digest=row.get('census_sha256')
        else:
            extra=['sites_audit::entries',
                   'sites_probe::sites_boundary_vectors' if mode=='probe' else 'sites_generated::readers']
            if mode=='adapter': extra.append('sites_committed::committed_replies')
            added=Counter(('exact-core-plan',test,'ok') for test in extra)
            row.update(extra_tests=extra,original_tests_preserved=outcomes==original+added,
                       same_census=bool(digest and digest==row.get('census_sha256')))
            passed &= row['original_tests_preserved'] and row['same_census']
        print(row,flush=True)
        evidence['rungs']['2' if mode=='probe' else '3'].append(row)
        passed &= row['exit']==0 and len(row['packages'])==2
    checks,ok=audit(work)
    evidence['rungs']['2'].append(checks)
    print(checks,flush=True)
    return passed and ok
