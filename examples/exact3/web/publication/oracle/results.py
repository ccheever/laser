"""Compare the live dependent with the same tests on the pinned, untouched tree."""
import hashlib
import json
import re
from pathlib import Path

SUMMARY = re.compile(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',re.M)

def suites(text):
    rows=[]
    for result,passed,failed,ignored,measured,filtered in SUMMARY.findall(text):
        assert int(filtered)==int(measured)==0 and (result=='FAILED')==bool(int(failed))
        rows.append(dict(passed=int(passed),failed=int(failed),ignored=int(ignored)))
    return rows

def diagnostics(text):
    blocks={}
    for case,body in re.findall(r'^---- (\S+) stdout ----\n(.*?)(?=^---- |^failures:|^test result:)',text,re.S|re.M):
        assert case not in blocks
        blocks[case]=re.sub(r'\(\d+\) panicked at','(thread) panicked at',body.strip())
    return blocks

def dependent(text,code):
    rows=suites(text)
    assert len(rows)==1 and rows[0]['passed']>0, 'missing or incomplete routes suite'
    counts=rows[0]
    assert code==(101 if counts['failed'] else 0), 'unexpected Cargo exit'
    cases=diagnostics(text)
    assert len(cases)==counts['failed'], 'missing failure diagnostics'
    assert all('panicked at' in body for body in cases.values())
    # Cargo brackets libtest. Inside the test run Bun can print its own
    # error lines, which still participate in the full diagnostic comparison.
    summary=SUMMARY.search(text)
    start=re.search(r'^running (\d+) tests?$',text[:summary.start()],re.M)
    assert start and int(start[1])==sum(counts.values()), 'incomplete test run'
    assert not re.search(r'^error',text[:start.start()],re.M), 'Cargo build failure'
    errors=re.findall(r'^error.*$',text[summary.end():],re.M)
    if code:
        assert errors and re.fullmatch(r'error: test failed(?:, to rerun pass .+)?',errors[0])
        assert errors[1:] in ([],['error: 1 target failed:']), 'non-test Cargo failure'
    else:
        assert not errors, 'unexpected Cargo error'
    return counts,cases

def compare(stock,control_code,mixed,mixed_code):
    ref,expected=dependent(stock,control_code)
    got,actual=dependent(mixed,mixed_code)
    allowed=set(re.findall(r'^---- (\S+) stdout ----$',Path('oracle/routes-failures.txt').read_text(),re.M))
    assert set(expected)<=allowed, 'unrecognized stock failures '+str(sorted(set(expected)-allowed))
    assert ref==got, ('dependent counts differ',ref,got)
    assert expected.keys()==actual.keys(), ('different failing tests',sorted(expected),sorted(actual))
    for name in expected:
        assert expected[name]==actual[name], 'different diagnostic for '+name
    return dict(control=ref,control_exit=control_code,adapter_exit=mixed_code,
                matched=True,failures=sorted(actual),
                diagnostic_sha256={k:hashlib.sha256(actual[k].encode()).hexdigest() for k in sorted(actual)})

def collect(stage,text):
    stage['commands'] += [l for l in text.splitlines() if l.startswith('cargo test ')]
    for line in text.splitlines():
        if line.startswith('control comparison '):
            stage['routes']=json.loads(line[len('control comparison '):])
    rows=suites(text)
    stage['suites']=rows
    for k in ('passed','failed','ignored'):
        stage[k]=sum(row[k] for row in rows)
    stage['tests']=stage['passed']+stage['failed']
    stage['failures']=sorted(diagnostics(text))
    if 'routes' in stage:
        stage['status']='partial adapter only, matched live Rust control'
        stage['rung3_passed']=False

def guard_tests():
    # Exercise the comparison on real failure blocks. Change one observable
    # at a time, including a bad control or an incomplete Cargo execution.
    output='running 112 tests\n'+Path('oracle/routes-failures.txt').read_text()+'\nerror: test failed\n'
    name=next(iter(diagnostics(output)))
    compare(output,101,output,101)
    bun="error: Cannot find native binding\nerror: Cannot find module '../rolldown-binding.linux-x64-gnu.node'\n"
    linux=output.replace('panicked at','panicked at\n'+bun,1)
    compare(linux,101,linux,101)
    success='running 1 test\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out'
    compare(success,0,success,0)
    bad=output.replace(name,'different_test')
    cases=[('error: build failed\n'+output,101,output,101),
           (linux,101,output,101),(output,101,output+bun,101),
           (output,101,output.replace('error: test failed',''),101),
           (output,101,bad,101),(bad,101,bad,101),
           (output,101,output.replace('panicked at','panicked at changed'),101),
           (output,101,output.replace(' passed;','0 passed;'),101),
           (output,101,output+'error: build failed\n',101),
           (output,101,output,0),(output,101,'',101),(success,0,output,101)]
    for case in cases:
        try:
            compare(*case)
        except AssertionError:
            continue
        raise AssertionError('accepted a mismatched dependent run')
    return len(cases)
