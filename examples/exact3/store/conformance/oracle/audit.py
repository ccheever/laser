# Extra guard cases found by kmutate, run independently of the large schedules.
source=(here/'oracle/audit.lsrk').read_text()
def guards(program, negative):
    (s/'audit.lsrk').write_text(program+'\n'+source)
    result=k_tests('audit.lsrk',negative)
    assert result['arms']==evidence['rung2']['arms']
    if negative:
        assert result['failed']>0
    else:
        assert result['passed']==source.count('pub fn test_')
    return result['passed']
checks=dict(passed=guards(code,False),mutations=[])
for line in (here/'oracle/audit.tsv').read_text().splitlines():
    name,a,b=line.split('\t')
    assert code.count(a)==1, a
    guards(code.replace(a,b),True)
    checks['mutations'].append(name)
evidence['boundary_checks']=checks
