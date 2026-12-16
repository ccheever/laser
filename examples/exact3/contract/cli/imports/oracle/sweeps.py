"""Validate recorded per-module sweeps. Run only the changed stage."""
import csv, hashlib, json, shutil
from pathlib import Path
from group_runner import work, evidence, repo, oracle, run

def digest(paths):
    return {str(p.relative_to(repo.parent.parent.parent)):hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(paths)}

def inputs(name):
    common=[repo.parent/'shared/shared.lsrk',repo.parent/'paths/workspace_policy.lsrk',
            repo/'vendor/base/text.lsrk']
    if name=='fix_walk':
        return common+[repo/'fix_walk.lsrk',repo/'fix_walk_test.lsrk',
                       oracle/'fix_walk.tsv',oracle/'fix_walk.py',oracle/'fix_walk.rs',
                       oracle/'adapter/fix_walk.rs',oracle/'sweeps.py']
    syntax=list((repo/'vendor/contract/syntax').rglob('*.lsrk'))
    if name=='member_join':
        return syntax+[repo/'member_join.lsrk',repo/'member_join_test.lsrk',oracle/'member_join.py']
    return common+syntax+[repo.parent/'shared/context.lsrk',repo.parent/'shared/diagnostics.lsrk',
        repo/'order',*(repo/(n+'.lsrk') for n in (repo/'order').read_text().split()),
        repo/'recovery_test.lsrk',repo/'walk_test.lsrk',oracle/'stage.py',oracle/'recovery.py',
        oracle/'members.tsv',oracle/'refused.tsv',oracle/'edits.tsv',oracle/'audit.py']

def retain(name):
    record=json.loads((oracle/'audits'/(name+'.json')).read_text())
    assert record['pin']==evidence['compiler_pin'], 'different mutation compiler for '+name
    assert record['inputs']==digest(inputs(name)), 'changed mutation inputs for '+name
    step=record['step']
    assert step['mutations']
    ledger=list(csv.DictReader((repo/'mutation-survivors.tsv').open(),delimiter='\t'))
    for row in step['mutations']:
        if row['result']=='refused': continue
        assert row['result']=='SURVIVED' and any(all(item[k]==row[k] for k in ('file','line','was','became'))
            and item['reason'] for item in ledger),row
    evidence['rungs']['2'].append(dict(step,recorded_pin=record['pin'],inputs=record['inputs']))
    print('retained',name,len(step['mutations']),record['pin'][:8])

def sweep_fix():
    folder=work/'fix-audit'
    folder.mkdir(exist_ok=True)
    for item in ['fix_walk.lsrk','shared.lsrk','text.lsrk','workspace_policy.lsrk','fix_cases.txt',
                 'fix_methods.rs','fix_walk.rs']:
        shutil.copyfile(work/item,folder/item)
    path=work/'fix-audit.tsv'
    source='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    tests=(repo/'fix_walk_test.lsrk').read_text()
    (folder/'acyclic.txt').write_text(tests[tests.index('fn cli_fix_bad('):])
    fast='cat fix_walk.lsrk acyclic.txt > fast.lsrk && "$LASER" test fast.lsrk'
    replay='cat fix_walk.lsrk fix_cases.txt > test.lsrk && "$LASER" test test.lsrk'
    extra=('"$LASER" build fix_walk.lsrk --release --lean --emit-abi abi --static-lib libfix_walk.a'
           ' && rustc --edition=2024 -O fix_walk.rs -L native=. -l static=fix_walk -o compare && ./compare 15000')
    run(2,'audit_fix_walk',['kmutate','fix_walk.lsrk','--root','.', '--jobs','2','--max','40','--seed','1',
            '--timeout','90','--out',path,'--fast',source+fast,'--run',source+fast+' && '+replay+' && '+extra],cwd=folder,exits=(0,1))
    rows=list(csv.DictReader(path.open(),delimiter='\t'))
    assert len(rows)==40
    record=dict(pin=evidence['compiler_pin'],inputs=digest(inputs('fix_walk')),
                step=dict(evidence['rungs']['2'][-1],mutations=rows))
    (work/'fix-audit.json').write_text(json.dumps(record,indent=2)+'\n')
    print([v for v in rows if v['result']!='refused'])

if __name__=='__main__': sweep_fix()
