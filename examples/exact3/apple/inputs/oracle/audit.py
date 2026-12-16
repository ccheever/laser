"""Check the generated joins too, including Rust-derived replay functions."""
from collections import Counter
import re

def audit(source):
    names=Counter(re.findall(r'^(?:pub )?(?:fn|record|const|owner|sum) +(\w+)',source,re.M))
    duplicate=[n for n in names if names[n]>1]
    assert not duplicate,duplicate
    # Our comparisons only use literals. None needs the old dynamic needle form.
    for line in source.splitlines():
        if '.eq_at(' in line:
            for arg in re.findall(r'\.eq_at\([^,]+,\s*([^\s])',line):
                assert arg=='b',line
    assert 'Slice[i64]' not in source
    return source

def parity(run,laser,program,expected):
    import json
    result=json.loads(run(laser,'test',program,'--json','--native-timeout-ms','3600000'))
    assert result['test_report_version']==2 and result['ok'] and result['entry_errors']==0
    entry,=result['entries']
    assert entry['path']==str(program) and entry['status']=='complete'
    assert all(t['status']=='passed' for t in entry['tests'])
    assert result['passed']==len(entry['tests'])==expected>0 and result['failed']==0
    print(program.name,result['passed'],'passed',result['arms'],flush=True)
    return result['passed']
