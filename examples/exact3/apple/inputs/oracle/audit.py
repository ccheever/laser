"""Check the generated joins too, including Rust-derived replay functions."""
from collections import Counter
import re

def audit(source):
    names=Counter(re.findall(r'^(?:pub )?(?:fn|record|const|owner|sum) +(\w+)',source,re.M))
    duplicate=[n for n in names if names[n]>1]
    assert not duplicate,duplicate
    # Accept a complete byte literal, or the one explicitly bounded
    # variable comparison in the unchanged Apple session dependency.
    guarded='if app.len==bundle.len and app.eq_at(0,bundle): return 1'
    for line in source.splitlines():
        if line.strip()==guarded: continue
        for match in re.finditer(r'\.eq_at\s*\(',line):
            args=line[match.end():]
            assert re.match(r'[^,]+,\s*b"(?:[^"\\]|\\.)*"\s*\)',args),line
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

def guard_cases():
    audit('if app.len==bundle.len and app.eq_at(0,bundle): return 1')
    audit('if s.eq_at(i,b"body"): return true')
    refused=0
    for arg in ('bundle','b','b"body"+extra','bundle[0]','word'):
        try: audit('if app.eq_at(0,'+arg+'): return 1')
        except AssertionError: refused+=1
        else: raise AssertionError(arg)
    return refused
