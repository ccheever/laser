"""Run both unmodified suites, including failures, and require per-case K calls."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import shlex
import subprocess
from observe import inventory

COMMAND = ['cargo','test','--offline','--locked','--no-fail-fast',
           '-p','exact-core-plan','-p','exact-core-cost','--','--test-threads=1','--show-output']


def test_env(env):
    return dict(env, CARGO_PROFILE_TEST_DEBUG='0', CARGO_PROFILE_DEV_DEBUG='0')


def run_cargo(cmd, cwd, env, log):
    print(log.name,shlex.join(cmd),flush=True)
    with log.open('w') as stream:
        p = subprocess.run(cmd,cwd=cwd,env=test_env(env),stdout=stream,stderr=subprocess.STDOUT)
    return p.returncode,log.read_text()


def full(work,rust,tree,env,side,rows,clean):
    census = work/(side+'.tsv')
    groups = inventory(rust)
    selected = ','.join(case for names in groups.values() for case in names)
    config = dict(env,EXACT_CORE_PLAN_CENSUS_OUTPUT=str(census),CP_CASE_TRACE=selected)
    status,out = run_cargo(COMMAND,tree,config,work/(side+'.log'))
    entry = dict(command=shlex.join(COMMAND), side=side, exit=status)
    rows.append(entry)
    tests = Counter(re.findall(r'^test (.*?) \.\.\. (ok|FAILED|ignored)',out,re.M))
    counts = re.findall(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',out,re.M)
    totals = [sum(int(c[i]) for c in counts) for i in range(3)]
    entry.update(zip(('passed','failed','ignored'),totals))
    if status:
        entry['errors'] = [clean(line) for line in out.splitlines()
                           if 'panicked at' in line or line.startswith(('error','census differs','test result: FAILED'))]
        print(entry['errors'][:10],flush=True)
    entry['failures'] = [name for name,result in tests if result=='FAILED']
    held = re.search(r'HELD first revision: one row (\d+) bytes, 10,000 rows (\d+), (\d+) a row',out)
    if held:
        entry['first_revision_bytes'] = dict(zip(('one','ten_thousand','per_row'),map(int,held.groups())))
    for package in ('plan','cost'):
        parts = re.findall(r'^\s*(?:Running [^\n]*?exact-core-'+package+r'/[^\n]*|Doc-tests exact_core_'+package+
                           r')\n(.*?)(?=^\s*(?:Running |Doc-tests )|\Z)',out,re.M|re.S)
        samples = re.findall(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;', '\n'.join(parts), re.M)
        entry[package] = [sum(int(c[i]) for c in samples) for i in range(3)]
    if census.exists():
        entry['census_sha256'] = hashlib.sha256(census.read_bytes()).hexdigest()
    report = {}
    for case,body in re.findall(r'^---- (.*?) stdout ----\n(.*?)(?=^---- |^successes:|^failures:|^test result:|\Z)',out,re.S|re.M):
        report[case] = sorted(set(re.findall(r'^@returned (\S+)',body,re.M)))
    assert tests and totals[0] and sum(tests.values())==sum(totals), 'incomplete Cargo results'
    for group,names in groups.items():
        assert all(tests[name,'ok']==1 for name in names), group
    entry['assigned'] = {k:len(v) for k,v in groups.items()}
    if side=='linked':
        calls = {name:report.get(name,[]) for names in groups.values() for name in names}
        entry['calls'] = calls
        entry['unreached'] = [k for k,v in calls.items() if not v]
        print('No recorded K call',entry['unreached'],flush=True)
    assert all('Doc-tests exact_core_'+package in out for package in ('cost','plan'))
    assert 'error: doctest failed' not in out
    assert bool(status)==bool(entry['failures'])
    return tests


def require_calls(calls,required):
    missing = {name for name,case in required.items() if name not in calls[case]}
    if missing:
        raise ValueError('missing native returns '+str(sorted(missing)))


def bypass(work,tree,env,rows,after):
    cmd = ['cargo','test','--offline','--locked','-p','exact-core-plan','-p','exact-core-cost',
           '--no-run','--message-format=json-render-diagnostics']
    status,data = run_cargo(cmd,tree,env,work/'executables.log')
    rows.append(dict(command=shlex.join(cmd),exit=status))
    assert status==0
    binaries = {item['target']['name']: item['executable'] for line in data.splitlines()
                if line.startswith('{') for item in [json.loads(line)] if item.get('executable')
                and '#exact-core-plan@' in item['package_id']}
    calls = after['calls']
    targets = {case:group if group!='unit' else 'exact_core_plan'
               for group,names in inventory(tree).items() for case in names}
    required = json.loads(Path(__file__).with_name('entries.json').read_text())
    require_calls(calls,required)
    # Every entry used by the assigned tests gets an actual early return
    # in a new process. Prefer the smallest case that exercised the entry.
    witnesses = {}
    for case in sorted(calls,key=lambda k:(len(calls[k]),k)):
        for name in calls[case]:
            witnesses.setdefault(name,case)
    witnesses.update(required)
    def attempt(name, case, stage, stock_nan=False):
        binary = targets[case]
        args = ['--exact',case,'--test-threads=1','--show-output']
        config = dict(env,CP_CASE_TRACE=case)
        if stage:
            config['CP_CASE_'+stage] = name
        if stock_nan:
            config['CP_CASE_STOCK_NAN'] = '1'
        label = ('stock_' if stock_nan else '')+(stage or 'intact').lower()
        status,out = run_cargo([binaries[binary],*args],tree/'engine/core-plan',
                               config,work/(label+'_'+name+'.log'))
        lines = set(out.splitlines())
        received = f'@returned {name}' in lines
        changed = f'@changed {name}' in lines
        skipped = f'@skipped {name}' in lines
        fallback = f'@stock {name}' in lines
        results = re.findall(r'^test (.*?) \.\.\. (ok|FAILED)$',out,re.M)
        assert received == (stage!='SKIP') and skipped == (stage=='SKIP'), (label,name)
        assert changed == (stage=='AFTER') and fallback == stock_nan, (label,name)
        assert (status,results) in [(101,[(case,'FAILED')]),(0,[(case,'ok')])], (label,name)
        row = dict(seed=label+' '+name,command=shlex.join([binary,*args]),exit=status,
                   returned=received,changed=changed,skipped=skipped,stock_answer=fallback)
        rows.append(row)
        if not stock_nan:
            row['mutation_refused'] = status==101
        return status==101

    # A passing test is NEVER a refusal. Require both an early return
    # and a replacement after the successful native call to fail it.
    results = {stage:[] for stage in ('SKIP','AFTER')}
    for name,case in sorted(witnesses.items()):
        for stage,failed in results.items():
            if not attempt(name,case,stage):
                failed.append(name)
    # Red-team the same after-call challenge with the original Rust body.
    # The case must still pass despite the wrong K answer. Such an adapter
    # would violate the check above, even though it logged a K return.
    case = witnesses['ce_one_nan']
    stock_intact = attempt('ce_one_nan',case,None,True)
    stock_changed = attempt('ce_one_nan',case,'AFTER',True)
    assert not stock_intact and not stock_changed, 'Rust substitution control did not preserve the answer'
    after['bypasses'] = dict(entries=len(witnesses),
        early_returns_refused=len(witnesses)-len(results['SKIP']),
        after_call_changes_refused=len(witnesses)-len(results['AFTER']),
        rust_fallback_detected='ce_one_nan' not in results['AFTER'])
    assert not any(results.values()), results
