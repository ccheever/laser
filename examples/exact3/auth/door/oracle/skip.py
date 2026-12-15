"""Exercise an actual early return in every generated door binding."""
import json
import os
import subprocess


def reject_skips(run, tree, work, exports, vectors):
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
    calls.setdefault('ad_unstored',[]).append(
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
            if name!='ad_unstored':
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
    return refused
