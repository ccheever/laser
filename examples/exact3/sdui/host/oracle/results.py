"""Validate the compiler's complete test inventory, including negative runs."""
import json,re

def checked(row,log,path,expected=None):
    r=json.loads(log)
    row['results']=r
    assert r['test_report_version']==2 and r['entry_errors']==0 and not r['fuel_exhausted'],r
    assert r['ok']==(expected is None) and row['exit']==(0 if expected is None else 1),r
    assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'},r
    entry,=r['entries']
    assert entry['path']==path.name and entry['status']=='complete',entry
    names=re.findall(r'^(?:pub )?fn (test_\w+)\(',path.read_text(),re.M)
    tests=entry['tests']
    assert names and sorted(names)==sorted(t['name'] for t in tests),entry
    bad={t['name'] for t in tests if t['status']=='failed'}
    assert len(bad)==r['failed'] and r['passed']==sum(t['status']=='passed' for t in tests),entry
    assert r['passed']+r['failed']==len(names)
    assert bad=={f['test'] for f in r['failures']},r
    assert expected in bad if expected else not bad,r
    return r
