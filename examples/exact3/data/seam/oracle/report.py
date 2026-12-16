"""Require an actual, complete v2 test run, including for a rejected mutant."""
import json

def tests(output, path, *, mutant=False):
    report=json.loads(output)
    assert report['test_report_version']==2 and report['entry_errors']==0
    entry,=report.pop('entries')
    assert entry['path']==str(path) and entry['status']=='complete' and entry['error'] is None,entry
    results=[test['status'] for test in entry['tests']]
    assert results and set(results)<={'passed','failed'},results
    assert results.count('passed')==report['passed'] and results.count('failed')==report['failed']
    assert set(report['arms'])=={'pilot','native-o3','native-asan-ubsan'}
    assert report['ok']==(not mutant) and (report['failed']>0)==mutant and not report['fuel_exhausted']
    report['entry_status']=entry['status']
    return report
