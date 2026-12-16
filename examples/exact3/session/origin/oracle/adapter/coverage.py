"""Index the unmodified Rust cases separately from portable K vectors."""
from pathlib import Path
from collections import Counter
import csv

def index(tree,log,report):
    with Path('coverage.csv').open() as f:
        rows=list(csv.DictReader(f))
    paths=[r['rust_path'] for r in rows]
    assert len(set(paths))==len(rows)==18 and sum(int(r['rust_lines']) for r in rows)==4844
    assert {r['rust_path'] for r in rows if r['kind']=='test'}==set(report['files'])
    for path in paths:
        assert (tree/path).is_file()
    calls={name for arm in log['trace'].values() for name,entries in arm['entries'].items() if entries}
    calls.update(name for name,trial in log['children'].items() if trial['matched'])
    n=Counter()
    for file in report['files'].values():
        cases=set(file['cases'])
        both=cases.intersection(file['passed']['stock'],file['passed']['k'])
        file['no_trace']=sorted(cases-calls)
        file['missing_result']=sorted(cases-both)
        n['cases']+=len(cases)
        n['passed_both']+=len(both)
        n['traced']+=len(both.intersection(calls))
        n['fully_traced_files']+=int(cases==both.intersection(calls))
    report['test_totals']=dict(n)
    report['integrated'] &= n['passed_both']==n['cases']==73
    # Prove that the account launch test embedded in origin.rs also ran.
    name='origin::account_launch_tests::launch_admits_flat_and_projected_account_envelopes_before_refusing_the_directory'
    report['account_launch']=name in calls and all(name in log[k]['session']['origin'] for k in ['stock','rung3'])
    report['integrated'] &= report['account_launch']
