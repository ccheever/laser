import re

case=re.compile(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',re.M)

def suite(text):
    tests=case.findall(text)
    failures=sorted(t for t,status in tests if status=='FAILED')
    counts={k:sum(status==k for _,status in tests) for k in ('ok','FAILED','ignored')}
    aborts=re.findall(r'^.*(?:overflowed its stack|fatal runtime error|signal: \d+).*$' ,text,re.M)
    groups={}
    for prefix in ['forma_cli','forma_gen','forma_icons','forma_motion','forma_export','forma_import','forma_import_css']:
        cases=[status for t,status in tests if t.startswith(prefix+'::')]
        groups[prefix]={k:cases.count(k) for k in ('ok','FAILED','ignored')}
    errors=re.findall(r'^error: test failed, to rerun pass .+$',text,re.M)
    return dict(tests=counts,groups=groups,failures=failures,aborts=aborts,errors=errors)
