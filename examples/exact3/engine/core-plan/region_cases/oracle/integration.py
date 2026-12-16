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
FAULTS = [
    ('cp_native_tables_selection_for_native','--lib',None,'tests::spellcheck_selects_the_native_field_reader'),
    ('ce_drive','--test','traps','numeric_addition_uses_the_runner_value_and_operand_traps'),
    ('ce_one_nan','--test','nan_bits','a_retained_value_holds_the_one_nan'),
    ('CpSession.send','--test','expressions','division_is_ieee_and_a_non_finite_quotient_refuses_the_turn'),
    ('cp_catalogue_uikit_viewport','--lib',None,'tests::the_uikit_viewport_follows_the_presenter_even_with_shared_web_metrics'),
]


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
    return tests


def bypass(work,tree,env,rows):
    cmd = ['cargo','test','--offline','--locked','-p','exact-core-plan','-p','exact-core-cost',
           '--no-run','--message-format=json-render-diagnostics']
    status,data = run_cargo(cmd,tree,env,work/'executables.log')
    rows.append(dict(command=shlex.join(cmd),exit=status))
    assert status==0
    binaries = {item['target']['name']: item['executable'] for line in data.splitlines()
                if line.startswith('{') for item in [json.loads(line)] if item.get('executable')
                and '#exact-core-plan@' in item['package_id']}
    for name,flag,test,case in FAULTS:
        binary = test or 'exact_core_plan'
        args = ['--exact',case,'--test-threads=1']
        status,out = run_cargo([binaries[binary],*args],tree/'engine/core-plan',
                               dict(env,CP_CASE_SKIP=name),work/(name+'.log'))
        rows.append(dict(seed='bypass '+name,command=shlex.join([binary,*args]),exit=status,
                         mutation_refused=status!=0 and f'test {case} ... FAILED' in out))
        assert rows[-1]['mutation_refused'], (name,out[-600:])
