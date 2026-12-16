"""Complete an aborted it target without changing its code or thread stacks."""
import collections
import os
from pathlib import Path
import re
import shlex
import subprocess

root = Path(__file__).resolve().parents[1]
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target/'contract-check'
tree = work/'tree'
adapter = root.parent/'oracle/adapter/integrate.py'
fixtures = target.parent/'contract-fixtures'
recovery = {'commands': []}


def run(label, command, cwd):
    process = subprocess.run(command, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(label+'.log')).write_bytes(process.stdout)
    line = shlex.join(map(str,command))
    for path,name in ((work,'$WORK'),(root.parent,'$CLI')):
        line = line.replace(str(path),name)
    recovery['commands'].append(dict(name=label,command=line,exit=process.returncode,
                                     cwd=str(cwd).replace(str(work),'$WORK')))
    return process.returncode,process.stdout.decode(errors='replace')


def collect(stage, binary):
    print('Listing',stage,flush=True)
    cwd = tree/'contract/cli'
    code,listing = run(stage+'_list',[binary,'--list','--format','terse'],cwd)
    assert code == 0
    names = re.findall(r'^(\S+): test$',listing,re.M)
    depth = [n for n in names if n.startswith('stack_depth::')]
    assert len(set(names))==len(names)>len(depth)>0
    statuses = {}
    # The explicit test stacks are part of the assertion. Keep even the
    # aborting cases and let each run to completion in its own process.
    groups = [([name],['--exact',name]) for name in depth]
    groups.append(([n for n in names if n not in depth],['--skip','stack_depth::']))
    for index,(expected,args) in enumerate(groups):
        code,text = run(stage+'_'+str(index),[binary,'--test-threads=2',*args],cwd)
        results = dict(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',text,re.M))
        if code < 0 and len(expected)==1 and 'stack overflow' in text:
            results = {expected[0]:'stack overflow'}
        else:
            assert code in (0,101) and (code==0)==('FAILED' not in results.values()), (stage,index,code)
        assert set(results)==set(expected) and not set(results).intersection(statuses), (stage,index)
        statuses.update(results)
        recovery['commands'][-1]['counts'] = dict(collections.Counter(results.values()))
    assert set(statuses)==set(names)
    counts = dict(collections.Counter(statuses.values()))
    recovery[stage] = dict(counts=counts,tests=len(names),
                           exceptions={k:v for k,v in statuses.items() if v!='ok'})
    print(stage,counts,flush=True)
    return statuses


def complete(evidence):
    os.environ.update(TMPDIR=str(fixtures),CARGO_TARGET_DIR=str(tree/'target'),
                      CARGO_MANIFEST_DIR=str(tree/'contract/cli'))
    result = {}
    for stage in ('adapter','reference'):
        log = (work/(stage+'_suite.log')).read_text()
        binary = tree/re.search(r'Running tests/it/main.rs \(([^)]+)\)',log)[1]
        if stage=='reference':
            print('Restoring stock tree',flush=True)
            code,_ = run('restore',['python3',adapter,'stock','agent'],work)
            assert code==0
            code,_ = run('rebuild',['cargo','test','--offline','--locked','--no-run',
                                    '-p','contract','-p','exact-agent-mcp'],tree)
            assert code==0
        result[stage] = collect(stage,binary)
        # Cargo has no summary for an aborted binary. Preserve its raw
        # report and add this target only where the original summary is absent.
        original = next(x for x in evidence['rungs']['3'] if x['name']==stage+'_suite')
        section = log.split('Running tests/it/main.rs (')[1].split('     Running ')[0]
        totals = dict(original['contract'])
        if 'test result:' not in section:
            assert 'stack overflow' in section
            for status,key in [('ok','passed'),('ignored','ignored'),('FAILED','failed'),('stack overflow','aborted')]:
                totals[key] = totals.get(key,0)+recovery[stage]['counts'].get(status,0)
        recovery[stage]['contract'] = totals
        recovery[stage]['still_missing'] = sorted(n for n in original['missing_cases']
                                                  if result[stage].get(n)!='ok')
    a,b = result['reference'],result['adapter']
    assert set(a)==set(b)
    assert {n for n in a if a[n]=='ignored'} == {n for n in b if b[n]=='ignored'}
    recovery['differences'] = {n:[a[n],b[n]] for n in sorted(a) if a[n]!=b[n]}
    assert not any(recovery[s]['still_missing'] for s in result)
    assert all(v[1]=='ok' for v in recovery['differences'].values()),recovery['differences']


def compare(evidence):
    # Preserve both original suite exits and failure lists. A matching
    # baseline passes the differential only. It cannot establish rung 3.
    suites = [x for x in evidence['rungs']['3'] if x['name'].endswith('_suite')]
    assert [x['name'] for x in suites]==['reference_suite','adapter_suite']
    assert all(x['exit'] in (0,101) for x in suites)
    failures = []
    permitted = {'reference_suite','adapter_suite'}
    if any('stack overflow' in (work/(x['name']+'.log')).read_text() for x in suites):
        evidence['it_recovery'] = recovery
        complete(evidence)
        for stage in ('reference','adapter'):
            if not recovery[stage]['still_missing']:
                permitted.add('missing integration tests in '+stage+'_suite')
    for entry in suites:
        name = entry['name']
        missing = 'missing integration tests in '+name
        if (entry['missing_cases'] and missing not in permitted) or not entry['agent_manifest']:
            failures.append('missing tests in '+name)
        if not entry['exact-agent-mcp']['passed']:
            failures.append('missing dependent suite in '+name)
        if entry['exit'] and not entry['failures']:
            failures.append('unexplained Cargo exit in '+name)
        if any(entry[p]['failed'] for p in ('contract','exact-agent-mcp')) and not entry['failures']:
            failures.append('unidentified failures in '+name)
    if (set(evidence['suite_failed_steps'])-permitted or
            evidence['suite_driver_exit']!=int(bool(evidence['suite_failed_steps']))):
        failures.append('integration driver')
    baseline,adapted = suites
    if set(adapted['failures'])-set(baseline['failures']):
        failures.append('new failures')
    for package in ('contract','exact-agent-mcp'):
        if sum(adapted[package].values()) != sum(baseline[package].values()):
            failures.append('changed test count in '+package)
        if adapted[package]['ignored']!=baseline[package]['ignored']:
            failures.append('changed ignore count in '+package)
    return failures
