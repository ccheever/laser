"""Check completed ABI returns per case, including repeat invocations."""
from collections import Counter
from pathlib import Path
import os,re,subprocess
from suites import offline

manifest=Path('oracle/linked-coverage.tsv')

def counts(path):
    return Counter(tuple(line.split('\t')) for line in path.read_text().splitlines())

def record(folder):
    data=counts(folder/'calls.tsv')
    assert data and all(case!='?' for case,op in data)
    manifest.write_text(''.join(f'{case}\t{op}\t{n}\n' for (case,op),n in sorted(data.items())))

def verify(actual,want):
    if actual!=want:
        raise AssertionError(dict(missing=want-actual,unexpected=actual-want))

def audit(folder):
    expected=Counter()
    for row in manifest.read_text().splitlines():
        case,op,n=row.split('\t')
        assert (case,op) not in expected and int(n)>0
        expected[case,op]=int(n)
    actual=counts(folder/'calls.tsv')
    verify(actual,expected)
    totals=Counter()
    for (case,op),n in actual.items(): totals[op]+=n
    assert {'actions','first_request','view_walk','slots','slot_edit','label','assemble','schedule','gate',
            'site_host','request','tables','defaults','wire','mount'}<=totals.keys()
    # One missing return must fail even if the test result stayed identical.
    for key in actual:
        truncated=actual.copy()
        truncated[key]-=1
        try: verify(truncated,expected)
        except AssertionError: continue
        raise AssertionError(('accepted missing call',key))
    try: verify(Counter(),expected)
    except AssertionError: pass
    else: raise AssertionError('accepted stock Rust without K calls')
    return dict(completed=totals,cases=sorted(set(case for case,op in actual)),
                missing_call_controls=len(actual),rust_only_rejected=True)

def bypass(folder):
    # Re-run a real linked test with the selected wrapper returning an
    # error before its FFI call. Require the injection site to be reached
    # and the exact case to fail. No synthetic log can stand in for this.
    data=counts(folder/'calls.tsv')
    tests={}
    for label in ('templates','saves'):
        log=(folder/f'linked-{label}.log').read_text()
        for file,binary in re.findall(r'(?m)^     Running (.+?) \((.+)\)$',log):
            tests[Path(file).stem]=Path(binary)
    costs=Counter()
    for (case,op),n in data.items():costs[case]+=n
    outcomes={}
    for name in sorted({op for case,op in data}):
        case=min((case for case,op in data if op==name),key=lambda c:(costs[c],c))
        target='lib' if case.startswith('mutation::') else 'collection' if case.startswith('emitter_') else 'saves'
        trace=folder/'bypass.tsv'
        trace.write_text('')
        env=dict(os.environ,MUTATION_BYPASS=name,MUTATION_CALLS=str(trace),
                 NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
        cmd=[str(tests[target]),'--exact',case,'--nocapture']
        result=subprocess.run(offline(cmd),env=env,cwd=folder/'workspace/web',
            stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (folder/f'bypass-{name}.log').write_text(result.stdout)
        assert result.returncode and '1 failed' in result.stdout and 'bypassed '+name in result.stdout,(case,name,result.stdout[-400:])
        assert (case,name) not in counts(trace)
        outcomes[name]=case
    return dict(command='MUTATION_BYPASS=entry linked_test --exact case --nocapture',refused=outcomes)
