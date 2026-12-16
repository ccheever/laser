"""Exercise an actual early return in every generated door binding."""
import json
import os
import subprocess
from pathlib import Path


def controls(run, tree, work, exports, vectors, contract, gold):
    manifest = run('cargo','test','--locked','--offline','-p','exact-auth-door',
                   '--no-run','--message-format=json',cwd=tree)
    cases = {}
    for line in manifest.splitlines():
        item = json.loads(line)
        exe = item.get('executable')
        if not exe or not item['profile']['test']:
            continue
        names = subprocess.check_output([exe,'--list'],text=True,cwd=tree)
        for row in names.splitlines():
            if row.endswith(': test'):
                cases[row[:-6]] = (item['target']['name'],exe)
    calls = {}
    for row in (work/'exact-auth-door.tsv').read_text().splitlines():
        test,entry = row.split('\t')
        if test in cases:
            calls.setdefault(entry,[]).append(test)
    # This completion runs on a named worker rather than the test thread.
    calls.setdefault('ad_commit',[]).append(
        'an_answer_the_store_refused_outlives_its_door_and_is_committed_next')
    logs = work/'negative'
    logs.mkdir(exist_ok=True)
    refused = {}
    for name in sorted(exports):
        candidates = []
        if name in vectors:
            candidates.append(('door_vectors',[work.parent/'debug/examples/door_vectors']))
        for test in sorted(calls.get(name,[]), key=len):
            target,exe = cases[test]
            candidates.append((target+' --exact '+test,[exe,'--exact',test]))
        for label, command in candidates:
            env = dict(os.environ,AD_SKIP=name)
            if name!='ad_commit':
                env['AD_THREAD']='main' if label=='door_vectors' else command[-1]
            result = subprocess.run(command,env=env,
                                    cwd=tree,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                                    text=True,timeout=90)
            (logs/(name+'.log')).write_text(result.stdout)
            if result.returncode and 'Fail(987654)' in result.stdout:
                refused[name] = label
                break
            assert result.returncode==0, (name,label,result.stdout[-600:])
        assert name in refused, (name, 'no failing skipped-entry control',candidates)
    print('Skipped K entries refused',len(refused),flush=True)
    return refused, reject_answers(tree, work, exports, vectors, calls, cases, contract, gold)

FENCE_TEST = 'contract::eligible_hold_publishes_the_callback_value'
FENCE_EFFECTS = {
    'ad_stamp': 'new fence already passed',
    'ad_passed': 'new fence already passed',
    'ad_begin_hold': 'lease revision',
    'ad_visit_hold': 'callback count',
    'ad_finish_hold': 'published callback value',
}



def capture(door, linked=False):
    """Use verbatim private helpers for decisions the public API can mask."""
    import re
    from pathlib import Path
    parts=[]
    for stem,names in [('door',['account_kept_path']),('refresh',['spend','retryable'])]:
        text=(door/'src'/(stem+'.rs')).read_text()
        if linked:
            names.append('joined' if stem=='refresh' else 'retry_delay')
        else:
            parts.extend(re.findall(r'^const (?:CANCELLED|SPENT|RETRY|JOINED): [^;]+;',text,re.M))
        for name in names:
            start=text.index('fn '+name+'(')
            parts.append(text[start:text.index('}',start)+1] if name=='retry_delay'
                         else text[start:text.index('\n}',start)+2])
    examples=door/'examples'
    (examples/('installed.inc' if linked else 'reference.inc')).write_text('\n'.join(parts))
    if linked:
        with (examples/'door_answers.rs').open('a') as out:
            out.write(Path('oracle/measurements.rs').read_text())


MEASURE = 'measurements::private_results_match_the_reference'
OBSERVATIONS = {
    **{k:(FENCE_TEST,v) for k,v in FENCE_EFFECTS.items()},
    'ad_retry_ms': (MEASURE,'retry interval'),
    'ad_join_ms': (MEASURE,'join interval'),
    'ad_kept_path': (MEASURE,'kept path'),
    'ad_spend': (MEASURE,'spent state'),
    'ad_retryable': (MEASURE,'retry classification'),
    'ad_settled': ('cold_door_has_no_outstanding_work','cold door readiness'),
    'ad_waiting': ('cold_door_has_no_outstanding_work','cold door readiness'),
    'ad_literal': ('literal_header_stays_unchanged',''),
}

def fence_contract(run, tree, linked=False):
    manifest = run('cargo', 'test', '--locked', '--offline', '-p', 'exact-auth-door',
                   '--example', 'door_answers', '--no-run', '--message-format=json', cwd=tree)
    exe, = (item['executable'] for item in map(json.loads, manifest.splitlines())
            if item.get('executable') and item['target']['name']=='door_answers')
    output = run(exe, cwd=tree)
    for name,_ in OBSERVATIONS.values():
        if linked or name!=MEASURE:
            assert 'test '+name+' ... ok' in output, (name,output)
    return exe


def reject_answers(tree, work, exports, vectors, calls, cases, contract, gold):
    """Only a changed observation after a successful call counts here."""
    logs = work/'answers'
    logs.mkdir(exist_ok=True)
    refused = {}
    assert OBSERVATIONS.keys() <= exports
    # Prefer a known witness to avoid trying every case in turn.
    # The runtime trace still determines the available cases.
    preferred=dict(row.split('\t') for row in Path('oracle/answer-tests.tsv').read_text().splitlines())
    assert preferred.keys()<=exports
    for name in sorted(exports,key=lambda n:(n not in OBSERVATIONS,n)):
        if name in OBSERVATIONS:
            candidates = [('door_answers', contract, OBSERVATIONS[name][0])]
        else:
            candidates = []
            if name in vectors:
                candidates.append(('door_vectors', work.parent/'debug/examples/door_vectors', None))
            for test in sorted(set(calls.get(name, [])), key=lambda t: (len(t), t)):
                target, exe = cases[test]
                candidates.append((target, exe, test))
            if name in preferred:
                candidates.sort(key=lambda c:c[2]!=preferred[name])
        for label, exe, test in candidates:
            env = dict(os.environ, AD_ANSWER=name)
            if name!='ad_commit':
                env['AD_THREAD']=test or 'main'
            args = [exe] if test is None else [exe, '--exact', test, '--nocapture']
            r = subprocess.run(args, env=env, cwd=tree, capture_output=True, text=True, timeout=90)
            output = r.stdout+r.stderr
            (logs/(name+'.log')).write_text(output)
            changed = 'AD_CHANGED '+name+'\n' in r.stderr
            if test is None:
                failed = (r.returncode!=0 and 'panicked at' in r.stderr) or (r.returncode==0 and r.stdout!=gold)
            else:
                failed = r.returncode!=0 and 'test '+test+' ... FAILED' in r.stdout
            if changed and failed and OBSERVATIONS.get(name, ('',''))[1] in output:
                assert 'Fail(987654)' not in output
                refused[name] = label+(' --exact '+test if test else '')
                break
            assert r.returncode==0, (name,label,test,output[-600:])
        if name not in refused:
            print('Unobserved K answer', name, flush=True)
    print('Changed K answers refused',len(refused),'of',len(exports),flush=True)
    assert refused.keys()==exports, sorted(exports-refused.keys())
    return refused
