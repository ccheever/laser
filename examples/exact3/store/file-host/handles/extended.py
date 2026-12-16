"""Run feature-gated and hourly Rust cases through the handles adapter."""
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import tempfile

root = Path('handles')
report = root/'extended.json'
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'file_host_groups/handles'
hourly = 'native::handles_tests::a_gather_or_range_touches_fewer_run_files_than_the_cap'
inputs = {
    'src/native/handles_tests.rs': 'native::handles_tests::',
    'tests/native/checked.rs': 'native::checked::',
    'tests/native/read_work.rs': 'read_work::',
}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def names():
    result = {}
    for filename, prefix in inputs.items():
        path = Path(os.environ['RUST_TREE'])/'store/file-host'/filename
        text = path.read_text()
        tests = re.findall(r'#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn (\w+)', text)
        assert len(tests) == text.count('#[test]') > 0, filename
        for test in tests:
            result[prefix+test] = filename
    return result


def validate():
    original = json.loads((root/'evidence.json').read_text())
    data = json.loads(report.read_text())
    assert not original.get('failure')
    assert data['group_sha256'] == digest(root/'evidence.json')
    assert data['driver_sha256'] == digest(Path(__file__))
    expected = names()
    assert data['tests'].keys() == expected.keys()
    assert set(data['arms']) == set(original['rung2']['arms'])
    assert data['tests_passed'] > 0 and data['observations'] > 0
    entries = set(original['rung2']['omission_rejected']) & set(original['rung2']['answer_rejected'])
    for test, calls in data['tests'].items():
        assert calls and set(calls) <= entries, (test, calls)
    assert hourly in data['tests']
    return set(expected)


def execute():
    sys.path.insert(0,'oracle')
    os.environ['CARGO_TARGET_DIR'] = str(target)
    sys.argv[1:] = ['handles']
    import group
    import run
    work = run.work
    raw = group.setup()
    assert raw == (work/'host.lsrk').read_text()
    original = json.loads((root/'evidence.json').read_text())
    assert run.evidence['sha256'] == original['sha256']
    extern = ['--extern','fh_k='+str(work/'libfh_k.rlib'),'-Ldependency='+str(work)]
    os.environ['RUSTFLAGS'] = os.environ['RUSTDOCFLAGS'] = ' '.join(extern)
    os.environ['CARGO_TARGET_DIR'] = str(work/'integrated-target')
    os.environ['RUST_TEST_THREADS'] = '2'
    expected = names()
    hits = {}
    observed = set()
    workloads = [
        ('hourly', ['--lib',hourly,'--','--exact','--ignored'], {hourly}),
        ('observe', ['--features','observe','--test','files','--','native::checked::','read_work::'],
         {t for t in expected if not t.startswith('native::handles_tests::')}),
    ]
    # Include the other 18 default cases from this same adapter's stock run.
    default = set(expected)-set.union(*(batch for _,_,batch in workloads))
    def examine(text, records, cases):
        passed = set(re.findall(r'^test (\S+) \.\.\. ok$',text,re.M))
        assert cases <= passed, cases-passed
        for test in cases:
            rows = {row for name,row in records if name == test}
            assert rows, test
            observed.update(rows)
            hits[test] = sorted({r.split()[0] for r in rows})
    records = []
    for line in (work/'calls.txt').read_text().splitlines():
        test, sep, row = line.partition(' fh_')
        if sep: records.append((test, 'fh_'+row))
    examine((work/'exact-store-file-host.log').read_text(), records, default)
    for label,args,cases in workloads:
        with tempfile.TemporaryDirectory(dir=work) as folder:
            os.environ['FH_CAPTURE'] = folder
            text = run.run('rung3','cargo','test','--offline','--locked','--release','-p',
                           'exact-store-file-host',*args,cwd=work/'integration')
            (work/(label+'.log')).write_text(text)
            assert re.search(r'test result: ok\. '+str(len(cases))+r' passed; 0 failed; 0 ignored;',text), text[-700:]
            records = [p.read_text().split('\n') for p in Path(folder).iterdir()]
            examine(text, records, cases)
    os.environ.pop('FH_CAPTURE', None)
    rows = group.compare_observed(sorted(observed),extern)
    run.replay(raw,group.check_code(rows),'extended')
    arm = run.evidence['rung2']
    data = dict(group_sha256=digest(root/'evidence.json'), driver_sha256=digest(Path(__file__)),
                tests=hits,observations=len(rows),tests_passed=arm['tests'],arms=arm['arms'],
                commands=run.evidence['rung3']['commands']+arm['commands'])
    report.write_text(json.dumps(data,sort_keys=True,indent=2)+'\n')
    print('Verified',len(validate()),'handle cases and',len(rows),'observations')


if __name__ == '__main__':
    execute()
