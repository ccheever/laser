"""Rerun each archive, target, origin, client, catalog and rotation case from the same Cargo build, one call log per case."""
import hashlib,re,subprocess
from audit import audit

ROTATION=[('trust_r38_edges',4),('trust_rotation_crash',3)]

def collect(work,base,env,text,required,fingerprint,suites=None):
    folder=work/'case-logs'
    folder.mkdir(exist_ok=True)
    results={}
    if suites is None:
        suites=[('archive',31),('targets',8),('trust_recovery_edges',8),('trust_publish_origin_tests',2),('confined_and_http',6),('trust_confined_paths',2),('catalog_tests',10),('catalog_anchor_tests',1)]+ROTATION
    for suite,number in suites:
        pattern=r'(?m)^ +Running tests/'+suite+r'\.rs \(([^\n]+)\)\s*$'
        unit=suite in ('trust_publish_origin_tests','catalog_tests','catalog_anchor_tests')
        if unit:pattern=r'(?m)^ +Running unittests src/lib\.rs \(([^\n]+)\)\s*$'
        found=re.findall(pattern,text)
        if len(found)!=1:raise ValueError('expected one test executable for '+suite)
        binary=base/found[0]
        src=base/('src' if unit else 'tests')/(suite+'.rs')
        suite_env=dict(env)
        for key in ['XTC_CALLS','XTC_STORAGE_CALLS','XTC_FETCH_SYMBOLS','XTC_COMPRESS_CALLS']:
            suite_env.pop(key,None)
        listed=subprocess.run([binary,'--list'],cwd=base,env=suite_env,check=True,text=True,capture_output=True)
        tests=re.findall(r'^([a-zA-Z0-9_]+): test$',listed.stdout,re.M)
        if unit:
            prefix={'trust_publish_origin_tests':'trust_publish_origin::tests','catalog_tests':'catalog::tests','catalog_anchor_tests':'catalog::anchor_tests'}[suite]
            tests=re.findall(r'^('+prefix+r'::[a-zA-Z0-9_]+): test$',listed.stdout,re.M)
        assert len(tests)==number==src.read_text().count('#[test]'),(suite,tests)
        counts={}
        for test in tests:
            path=folder/(suite+'-'+test.replace('::','-'))
            path.write_bytes(b'')
            suite_env['XTC_SYMBOLS']=str(path)
            cmd=[binary,'--exact',test,'--test-threads=1']
            with path.with_suffix('.log').open('w') as log:
                result=subprocess.run(cmd,cwd=base,env=suite_env,stdout=log,stderr=subprocess.STDOUT)
            output=path.with_suffix('.log').read_text(errors='replace')
            if result.returncode or 'test result: ok. 1 passed; 0 failed;' not in output:
                raise RuntimeError(f'{suite} {test} failed\n'+output[-800:])
            counts[test]=audit(path,required,fingerprint)['symbols']
        if suite in ('trust_recovery_edges','trust_publish_origin_tests') or (suite,number) in ROTATION:
            for test,calls in counts.items():
                if not any(k.startswith('xtc_origin_') for k in calls):
                    raise ValueError('no K origin operation for '+test)
        results[suite]=dict(source_sha256=hashlib.sha256(src.read_bytes()).hexdigest(),
            command='test-binary --exact <case> --test-threads=1',passed=len(counts),calls=counts,
            unreached_cases=sorted(k for k,v in counts.items() if not v))
    return results
