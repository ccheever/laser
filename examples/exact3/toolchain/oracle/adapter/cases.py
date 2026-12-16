"""Run the original Cargo test binaries again, one call log per case."""
import hashlib,os,re,subprocess,sys
from pathlib import Path
from audit import audit

ROTATION=[('trust_r38_edges',4),('trust_rotation_crash',3)]

PUBLISH={'ledger_tests':('ledger::tests',1),'publish_tests':('tests',3),'qualification':('qualification::tests',2)}

UNIT = {
    'trust_publish_origin_tests': 'trust_publish_origin::tests',
    'catalog_tests': 'catalog::tests',
    'catalog_anchor_tests': 'catalog::anchor_tests',
    'fetch_tests': 'fetch::tests',
    'payload_tests': 'payload_tests',
    'http': 'http::tests',
    'local': 'local::bounded_read_tests',
}
EXTRA = [('fetch_tests', 1), ('payload_tests', 9), ('local', 3),
         ('http', 3 if sys.platform.startswith('linux') else 2)]
INLINE = {'local': b'bounded_read_tests', 'http': b'tests', 'qualification': b'tests'}


def original_tests(base, src, suite):
    relative = src.relative_to(base)
    original = (Path(os.environ['RUST_TREE']) / 'toolchain' / relative).read_bytes()
    actual = src.read_bytes()
    if suite in INLINE:
        marker = b'#[cfg(test)]\nmod ' + INLINE[suite] + b' {'
        assert original.count(marker) == actual.count(marker) == 1
        original = original[original.index(marker):]
        actual = actual[actual.index(marker):]
    assert original == actual, 'changed tests in ' + suite
    return actual


def collect(work,base,env,text,required,fingerprint,suites=None):
    folder=work/'case-logs'
    folder.mkdir(exist_ok=True)
    results={}
    if suites is None:
        suites=[('archive',31),('targets',8),('trust_recovery_edges',8),('trust_publish_origin_tests',2),('confined_and_http',6),('trust_confined_paths',2),('catalog_tests',10),('catalog_anchor_tests',1)]+EXTRA+ROTATION+[(k,n) for k,(_,n) in PUBLISH.items()]
    for suite,number in suites:
        pattern=r'(?m)^ +Running tests/'+suite+r'\.rs \(([^\n]+)\)\s*$'
        unit=suite in UNIT
        if unit:pattern=r'(?m)^ +Running unittests src/lib\.rs \(([^\n]+)\)\s*$'
        if suite in PUBLISH:pattern=r'(?m)^ +Running unittests src/publish_main\.rs \(([^\n]+)\)\s*$'
        found=re.findall(pattern,text)
        if len(found)!=1:raise ValueError('expected one test executable for '+suite)
        binary=base/found[0]
        src=base/('src' if unit or suite in PUBLISH else 'tests')/(suite+'.rs')
        suite_env=dict(env)
        for key in ['XTC_CALLS','XTC_STORAGE_CALLS','XTC_FETCH_SYMBOLS','XTC_COMPRESS_CALLS']:
            suite_env.pop(key,None)
        listed=subprocess.run([binary,'--list'],cwd=base,env=suite_env,check=True,text=True,capture_output=True)
        tests=re.findall(r'^([a-zA-Z0-9_]+): test$',listed.stdout,re.M)
        if unit:
            prefix=UNIT[suite]
            tests=re.findall(r'^('+prefix+r'::[a-zA-Z0-9_]+): test$',listed.stdout,re.M)
        if suite in PUBLISH:
            prefix=PUBLISH[suite][0]
            tests=re.findall(r'^('+prefix+r'::[a-zA-Z0-9_]+): test$',listed.stdout,re.M)
        actual=original_tests(base,src,suite)
        # The source includes a Windows-only local test and a Linux-only
        # CA remedy test. Check both the source and the executable counts.
        declared={'http':3,'local':4}.get(suite,number)
        assert actual.count(b'#[test]')==declared and len(tests)==number,(suite,tests)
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
        if suite=='archive':
            retention=counts['hourly_origin_retains_complete_records_and_shared_parts']
            if retention.get('xtc_archive_retention')!=8 or retention.get('xtc_archive_live')!=7:
                raise ValueError('unexpected K retention calls '+str(retention))
        if suite in ('trust_recovery_edges','trust_publish_origin_tests') or (suite,number) in ROTATION:
            for test,calls in counts.items():
                if not any(k.startswith('xtc_origin_') for k in calls):
                    raise ValueError('no K origin operation for '+test)
        if suite in PUBLISH:
            for test,calls in counts.items():
                if not any(k.startswith(('xtc_publish_','xtc_ledger_','xtc_qualify_')) for k in calls):
                    raise ValueError('no K publishing operation for '+test)
        results[suite]=dict(source_sha256=hashlib.sha256(src.read_bytes()).hexdigest(),
            command='test-binary --exact <case> --test-threads=1',passed=len(counts),calls=counts,
            unreached_cases=sorted(k for k,v in counts.items() if not v))
        if suite in PUBLISH or suite in INLINE:
            results[suite]['test_source_sha256']=hashlib.sha256(actual).hexdigest()
    return results
