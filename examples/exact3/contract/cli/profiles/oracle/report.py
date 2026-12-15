"""Combine the completed stages of check.sh, preserving both suite failures."""
import csv
import hashlib
import json
import os
import sys
from pathlib import Path

work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'profiles'
root = Path(__file__).resolve().parent.parent
read = lambda name: json.loads((work/(name+'.json')).read_text())
report = read('diff')
steps = report['rungs']
failures = report['failed_steps']


def mutations():
    labels = [row[0] for row in csv.reader((root/'oracle/faults.tsv').open(),delimiter='\t')]
    results = read('seeded')
    steps['2'].append(dict(name='targeted',command='python3 oracle/negative.py',cwd='$PROFILES',
                           seeded=len(results),refused=sum(r['refused'] for r in results),cases=results))
    if sorted(labels)!=sorted(r['name'] for r in results) or not all(r['refused'] for r in results):
        failures.append('targeted')
    allowed = {tuple(r[:4]): r[4] for r in list(csv.reader(
        (root/'mutation-survivors.tsv').open(),delimiter='\t'))[1:]}
    for module in (root/'order').read_text().split():
        entry = read(module+'-audit')
        entry.update(name='kmutate_'+module,cwd='$WORK/audit_'+module)
        steps['2'].append(entry)
        if entry['exit'] not in [0,1] or not entry['seeded']:
            failures.append(entry['name'])
        checked=read(module+'-confirmation')
        if checked:
            entry['confirmation']={'command':'python3 oracle/confirm.py '+module,'cwd':'$PROFILES','results':checked}
        for row in entry['survivors']:
            key=tuple(row[k] for k in ('file','line','was','became'))
            result=next((v for v in checked if all(v[k]==val for k,val in row.items())),None)
            if result and result['checks'] and all(t['witness'] for t in result['checks']):
                row['retested']='refused'
            elif key not in allowed or row['result']!='SURVIVED':
                failures.append(entry['name'])
            else:
                row['reason']=allowed[key]


def compare():
    suites = {}
    hashes={name:hashlib.sha256((work/name).read_bytes()).hexdigest()
            for name in ['abi/profiles.rs','libprofiles.a','libcli_k.rlib']}
    report['adapter_sha256']=hashes
    for name in ('watch','orientationlock','terminal','picker'):
        installed=(work/'tree/contract/cli/src'/(name+'.rs')).read_bytes()
        assert hashes['libcli_k.rlib'].encode() in installed
        assert installed.startswith((root/'oracle/adapter'/(name+'.rs')).read_bytes())
    assert (work/'tree/contract/cli/src/profile_view.rs').read_bytes()==b''.join(
        (root/'oracle/adapter'/name).read_bytes() for name in ('view.rs','run.rs'))

    rust=Path(os.environ['RUST_TREE']).resolve()
    verified=[]
    for name in ['control_roles','orientationlock','wakelock']:
        path=Path('contract/cli/tests/it')/(name+'.rs')
        assert (work/'tree'/path).read_bytes()==(rust/path).read_bytes()
        verified.append(str(path))
    for name in ['terminal','watch']:
        path=Path('contract/cli/src')/(name+'.rs')
        original=(rust/path).read_bytes()
        assert (work/'tree'/path).read_bytes().endswith(original[original.index(b'#[cfg(test)]\nmod tests {'):])
        verified.append(str(path)+'::tests')
    report['unmodified_test_sources']=verified
    for mode in ['stock','adapter']:
        suite=read(mode)
        suites[mode]=suite
        suite.update(name=mode,setup='python3 oracle/integrate.py '+mode,cwd='$WORK/tree')
        steps['3'].append(suite)
        if suite['exit'] or suite['contract']['failed'] or suite['dependent']['failed']:
            failures.append(mode)
        for scope in ['contract','dependent']:
            assert suite[scope]['passed']>0
        if not all(all(v.values()) for k,v in suite.items() if k.startswith(('src/','tests/'))):
            failures.append(mode+'_assigned')
        suite['assigned'] = {key:sum(values.values()) for key,values in suite.items()
                             if key.startswith(('src/','tests/'))}
    for scope in ['contract','dependent']:
        before,after=[suites[m][scope] for m in ('stock','adapter')]
        comparison=dict(same_tests=before['names_hash']==after['names_hash'],
                        new_failures=sorted(set(after['failures'])-set(before['failures'])),
                        resolved=sorted(set(before['failures'])-set(after['failures'])))
        report[scope+'_comparison']=comparison
        if not comparison['same_tests'] or comparison['new_failures']:
            failures.append(scope+'_comparison')
        print(scope,after['passed'],'passed',after['failed'],'failed',after['ignored'],'ignored',
              len(comparison['new_failures']),'new failures')


if __name__=='__main__':
    try:
        steps["2"].extend(read("wake"))
        steps["2"].extend(read("cases"))
        mutations()
        compare()
    except Exception as error:
        failures.append(str(error).replace(str(work),'$WORK'))
        raise
    finally:
        (root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    if failures:
        sys.exit('Failed stages: '+', '.join(failures))
